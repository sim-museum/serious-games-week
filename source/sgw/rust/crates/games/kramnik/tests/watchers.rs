// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use kramnik::net::{Event, Link, WATCHER_REFUSED};
use serde_json::json;

fn wait(rx: &Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end {
        if let Ok(e) = rx.recv_timeout(Duration::from_millis(50)) {
            if want(&e) {
                return e;
            }
        }
    }
    panic!("not heard");
}

fn none(rx: &Receiver<Event>, bad: impl Fn(&Event) -> bool, ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < end {
        if let Ok(e) = rx.recv_timeout(Duration::from_millis(20)) {
            assert!(!bad(&e), "{e:?}");
        }
    }
}

fn host(pw: &str, watchers: usize) -> (Link, Receiver<Event>) {
    let mut l = Link::new("Ann", pw, Some("test"));
    assert!(l.host(0, Some("127.0.0.1")));
    l.allow_watchers(watchers);
    let rx = l.events();
    (l, rx)
}

fn guest(name: &str, port: u16, pw: &str, watch: bool) -> (Link, Receiver<Event>) {
    let mut l = Link::new(name, pw, Some("test"));
    let rx = l.events();
    l.offer_room();
    if watch {
        l.offer_watch();
    }
    l.join("127.0.0.1", port);
    (l, rx)
}

#[test]
fn guests_beyond_the_seat_watch_and_cannot_play() {
    let (h, hrx) = host("", 2);
    let (bo, brx) = guest("Bo", h.port, "", false);
    assert_eq!(wait(&hrx, |e| matches!(e, Event::Connected(_))), Event::Connected("Bo".into()));
    let (cy, crx) = guest("Cy", h.port, "", false);
    assert!(matches!(wait(&hrx, |e| matches!(e, Event::Watcher(..))), Event::Watcher(_, n) if n == "Cy"));
    let (_di, _drx) = guest("Di", h.port, "", true);
    assert!(matches!(wait(&hrx, |e| matches!(e, Event::Watcher(..))), Event::Watcher(_, n) if n == "Di"));
    let (_ed, erx) = guest("Ed", h.port, "", true);
    assert!(matches!(wait(&erx, |e| matches!(e, Event::Closed(_))), Event::Closed(w) if w.contains("full")));
    assert_eq!(h.watcher_list().iter().map(|w| w.1.as_str()).collect::<Vec<_>>(), ["Cy", "Di"]);
    assert_eq!(h.send_watchers(&[("t", json!("watch")), ("sans", json!(["e4"])), ("build", json!("test"))]), 2);
    assert!(matches!(wait(&crx, |e| matches!(e, Event::Watch(_))), Event::Watch(v) if v["sans"] == json!(["e4"])));
    cy.send_move(0, "e4");
    assert_eq!(wait(&crx, |e| matches!(e, Event::Refused(_))), Event::Refused(WATCHER_REFUSED.into()));
    none(&hrx, |e| matches!(e, Event::Moved(..)), 200);
    cy.send_aids(&["move hints".into()], &["move_hints".into()]);
    assert!(matches!(wait(&hrx, |e| matches!(e, Event::WatcherAids(..))), Event::WatcherAids(_, ids) if ids == &["move_hints".to_string()]));
    cy.close();
    assert!(matches!(wait(&hrx, |e| matches!(e, Event::WatcherLeft(..))), Event::WatcherLeft(_, n) if n == "Cy"));
    h.send_move(0, "d4");
    assert_eq!(wait(&brx, |e| matches!(e, Event::Moved(..))), Event::Moved(0, "d4".into()));
    none(&hrx, |e| matches!(e, Event::Closed(_) | Event::Lost(_)), 200);
    bo.close();
    h.close();
}

#[test]
fn the_first_guest_may_only_watch_and_a_watcher_takes_a_left_seat() {
    let (h, hrx) = host("", 8);
    let (_cy, crx) = guest("Cy", h.port, "", true);
    assert!(matches!(wait(&hrx, |e| matches!(e, Event::Watcher(..))), Event::Watcher(_, n) if n == "Cy"), "Cy only watches: the seat stays free");
    let (bo, _brx) = guest("Bo", h.port, "", false);
    assert_eq!(wait(&hrx, |e| matches!(e, Event::Connected(_))), Event::Connected("Bo".into()));
    let (_di, _drx) = guest("Di", h.port, "", false);
    let id = match wait(&hrx, |e| matches!(e, Event::Watcher(..))) {
        Event::Watcher(id, n) => {
            assert_eq!(n, "Di");
            id
        }
        _ => unreachable!(),
    };
    assert!(!h.promote_watcher(id));
    bo.close();
    wait(&hrx, |e| matches!(e, Event::Closed(_) | Event::Lost(_)));
    assert!(h.promote_watcher(id));
    assert_eq!(h.peer_name(), "Di");
    h.send_room('b', "untimed", &[]);
    none(&crx, |e| matches!(e, Event::Room(_)), 200);
    assert_eq!(h.watcher_list().len(), 1);
    h.close();
}

#[test]
fn watchers_pass_the_password_and_a_host_without_watchers_says_full() {
    let (h, hrx) = host("fish", 8);
    let (_bo, _b) = guest("Bo", h.port, "fish", false);
    wait(&hrx, |e| matches!(e, Event::Connected(_)));
    let (_di, _d) = guest("Di", h.port, "fish", false);
    assert!(matches!(wait(&hrx, |e| matches!(e, Event::Watcher(..))), Event::Watcher(_, n) if n == "Di"));
    let (_cy, crx) = guest("Cy", h.port, "trout", true);
    assert_eq!(wait(&crx, |e| matches!(e, Event::Closed(_))), Event::Closed(iq_joinauth::WRONG.into()));
    assert_eq!(h.watcher_list().len(), 1);
    h.close();
    let (h2, h2rx) = host("", 0);
    let (_bo, _b) = guest("Bo", h2.port, "", false);
    wait(&h2rx, |e| matches!(e, Event::Connected(_)));
    let (_cy, c2) = guest("Cy", h2.port, "", false);
    assert_eq!(wait(&c2, |e| matches!(e, Event::Closed(_))), Event::Closed("this table is full".into()));
    h2.close();
}
