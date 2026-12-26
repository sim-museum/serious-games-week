// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_net::client::{Guest, GuestConfig, GuestEvent};
use biq_net::server::{Server, ServerConfig};
use std::time::{Duration, Instant};

fn join(port: u16, name: &str, seat: Seat, colour: &str) -> (Guest, std::sync::mpsc::Receiver<GuestEvent>) {
    let mut cfg = GuestConfig::new("127.0.0.1", port, name, Some(seat));
    cfg.colour = colour.into();
    Guest::start(cfg)
}

fn connected(rx: &std::sync::mpsc::Receiver<GuestEvent>) -> String {
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(10) {
        if let Ok(GuestEvent::Connected { colour, .. }) = rx.recv_timeout(Duration::from_millis(200)) {
            return colour;
        }
    }
    panic!("not seated");
}

#[test]
fn a_taken_colour_is_replaced_and_announced() {
    let keys: Vec<String> = iq_sgwplay::seats::PLAYER_COLOURS.iter().map(|c| c.0.to_string()).collect();
    let mut cfg = ServerConfig::new("Host", SOUTH);
    cfg.port = 0;
    cfg.colour = keys[0].clone();
    cfg.palette = keys.clone();
    let (server, _rx) = Server::start(cfg).expect("server");
    let port = server.port();
    let (_g1, rx1) = join(port, "Ann", NORTH, &keys[0]);
    assert_eq!(connected(&rx1), keys[1], "the host's colour is taken: the first free one");
    let (_g2, rx2) = join(port, "Bob", EAST, &keys[3]);
    assert_eq!(connected(&rx2), keys[3], "a free colour is kept");
    let (_g3, rx3) = join(port, "Cy", WEST, &keys[3]);
    assert_eq!(connected(&rx3), keys[2], "taken by Bob: the first free");
    let taken = server.colours_taken();
    assert_eq!(taken.len(), 4);
    let mut s = taken.clone();
    s.sort();
    s.dedup();
    assert_eq!(s.len(), 4, "no two players share a colour");
}
