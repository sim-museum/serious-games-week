// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use go::netplay::{Message, NetLink, WATCHER_REFUSED};
use serde_json::json;

fn wait(rx: &Receiver<Message>, t: &str) -> Message {
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end {
        if let Ok(m) = rx.recv_timeout(Duration::from_millis(50)) {
            if m.get("t").and_then(|v| v.as_str()) == Some(t) {
                return m;
            }
        }
    }
    panic!("no {t} message");
}

fn none_of(rx: &Receiver<Message>, t: &str, ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < end {
        if let Ok(m) = rx.recv_timeout(Duration::from_millis(20)) {
            assert_ne!(m.get("t").and_then(|v| v.as_str()), Some(t), "{m:?}");
        }
    }
}

fn guest(name: &str, port: u16, password: &str, watch: bool) -> (NetLink, Receiver<Message>) {
    let (mut l, rx) = NetLink::with_channel(name, password, Some("test"));
    if watch {
        l.offer_watch();
    }
    l.join("127.0.0.1", port, Duration::from_secs(2)).unwrap();
    (l, rx)
}

#[test]
fn guests_beyond_the_seat_watch_and_cannot_play() {
    let (mut host, hrx) = NetLink::with_channel("Ann", "", Some("test"));
    host.host(0, "127.0.0.1").unwrap();
    host.allow_watchers(2);
    let port = host.port;
    let (mut bo, brx) = guest("Bo", port, "", false);
    assert_eq!(wait(&hrx, "hello")["name"], json!("Bo"), "the first guest plays");
    let (mut cy, crx) = guest("Cy", port, "", false);
    let w = wait(&hrx, "watcher");
    assert_eq!(w["name"], json!("Cy"), "the seat is taken: Cy watches");
    let (_di, _drx) = guest("Di", port, "", true);
    assert_eq!(wait(&hrx, "watcher")["name"], json!("Di"), "Di asked to watch");
    let (_ed, erx) = guest("Ed", port, "", true);
    let bye = wait(&erx, "closed");
    assert!(bye["why"].as_str().unwrap().contains("this game is full"), "{bye:?}");
    none_of(&hrx, "closed", 200);
    assert_eq!(host.watcher_list().iter().map(|w| w.1.as_str()).collect::<Vec<_>>(), ["Cy", "Di"]);
    assert_eq!(host.send_watchers(&[("t", json!("watch")), ("moves", json!(["D4"])), ("build", json!("test"))]), 2);
    assert_eq!(wait(&crx, "watch")["moves"], json!(["D4"]));
    cy.send(&[("t", json!("move")), ("n", json!(0)), ("gtp", json!("Q16"))]);
    assert_eq!(wait(&crx, "refused")["why"], json!(WATCHER_REFUSED));
    none_of(&hrx, "move", 200);
    cy.send(&[("t", json!("aids")), ("ids", json!(["top"]))]);
    assert_eq!(wait(&hrx, "watcher_aids")["ids"], json!(["top"]));
    cy.close();
    assert_eq!(wait(&hrx, "watcher_left")["name"], json!("Cy"));
    assert!(host.send(&[("t", json!("move")), ("n", json!(0)), ("gtp", json!("D4"))]));
    assert_eq!(wait(&brx, "move")["gtp"], json!("D4"));
    assert_eq!(host.watcher_list().len(), 1);
    bo.close();
    host.close();
}

#[test]
fn a_watcher_takes_the_seat_a_player_left() {
    let (mut host, hrx) = NetLink::with_channel("Ann", "", Some("test"));
    host.host(0, "127.0.0.1").unwrap();
    host.allow_watchers(8);
    let port = host.port;
    let (mut bo, _brx) = guest("Bo", port, "", false);
    wait(&hrx, "hello");
    let (_cy, crx) = guest("Cy", port, "", false);
    let id = wait(&hrx, "watcher")["id"].as_u64().unwrap();
    assert!(!host.promote_watcher(id), "the seat is still Bo's");
    bo.close();
    wait(&hrx, "closed");
    assert!(host.promote_watcher(id));
    assert!(host.watcher_list().is_empty());
    assert_eq!(host.peer_name(), "Cy");
    assert!(host.send(&[("t", json!("room")), ("seat", json!(0)), ("build", json!("test"))]));
    wait(&crx, "room");
    host.close();
}

#[test]
fn watchers_pass_the_same_password_check_and_none_without_the_hosts_leave() {
    let (mut host, hrx) = NetLink::with_channel("Ann", "fish", Some("test"));
    host.host(0, "127.0.0.1").unwrap();
    host.allow_watchers(8);
    let port = host.port;
    let (_bo, _brx) = guest("Bo", port, "fish", false);
    wait(&hrx, "hello");
    let (_di, _drx) = guest("Di", port, "fish", true);
    assert_eq!(wait(&hrx, "watcher")["name"], json!("Di"));
    let (_cy, crx) = guest("Cy", port, "trout", true);
    let bye = wait(&crx, "closed");
    assert_eq!(bye["why"], json!(iq_joinauth::WRONG));
    assert_eq!(host.watcher_list().len(), 1);
    host.close();
    let (mut h2, h2rx) = NetLink::with_channel("Ann", "", Some("test"));
    h2.host(0, "127.0.0.1").unwrap();
    let (_bo, _b) = guest("Bo", h2.port, "", false);
    wait(&h2rx, "hello");
    let (_cy, c2) = guest("Cy", h2.port, "", false);
    assert_eq!(wait(&c2, "closed")["why"], json!("this game is full"));
    h2.close();
}
