// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_net::*;
use std::net::UdpSocket;
use std::time::Duration;

fn feed(host: &mut NetLink, raw: &UdpSocket, port: u16, pkts: &[Vec<u8>]) {
    for p in pkts {
        raw.send_to(p, ("127.0.0.1", port)).unwrap();
    }
    std::thread::sleep(Duration::from_millis(100));
    host.poll(64);
}

#[test]
fn full_host_does_not_reassign_a_racer_every_packet() {
    for compat in [false, true] {
        let cfg = Config { compat: Compat { zero_id_refresh: compat, ..Compat::default() }, ..Config::default() };
        let port = if compat { 48521 } else { 48520 };
        let mut host = NetLink::open(port, None, &cfg).unwrap();
        let raw = UdpSocket::bind("127.0.0.1:0").unwrap();
        for lport in 0..8u16 {
            feed(&mut host, &raw, port, &[encode_pose(0, 0, 2, 1, 49000 + lport, [0.0; 6], 0)]);
        }
        assert_eq!(host.idof.len(), 8);
        let ninth = encode_pose(0, 0, 0, 1, 49100, [0.0; 6], 0);
        feed(&mut host, &raw, port, &[ninth.clone(), ninth.clone(), ninth.clone(), ninth]);
        let lines = host.log.iter().filter(|l| l.contains(":49100 is car")).count();
        assert_eq!(lines, if compat { 4 } else { 1 }, "compat={compat}");
    }
}

#[test]
fn listen_port_zero_is_not_learned_as_a_peer() {
    for compat in [false, true] {
        let cfg = Config { compat: Compat { learn_port0: compat, ..Compat::default() }, ..Config::default() };
        let port = if compat { 48531 } else { 48530 };
        let mut host = NetLink::open(port, None, &cfg).unwrap();
        let raw = UdpSocket::bind("127.0.0.1:0").unwrap();
        feed(&mut host, &raw, port, &[encode_pose(0, 0, 2, 1, 0, [0.0; 6], 0)]);
        assert_eq!(host.rx, 1);
        assert_eq!(host.peers.len(), if compat { 1 } else { 0 }, "compat={compat}");
    }
}
