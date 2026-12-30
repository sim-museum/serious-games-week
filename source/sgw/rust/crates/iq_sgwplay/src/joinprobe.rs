// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use crate::discovery::parse_address;

pub const WAIT: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq)]
pub enum JoinState {
    Joining,
    Connected,
    Failed(String),
}

pub fn probe_tcp(address: &str, default_port: i64, wait: Duration) -> Result<(), String> {
    let (h, p) = parse_address(address, default_port);
    let (Some(h), Some(p)) = (h, p) else {
        return Err("That address is not one I can read: host, or host:port.".to_string());
    };
    let shown = format!("{h}:{p}");
    let addrs: Vec<_> = match (h.as_str(), p as u16).to_socket_addrs() {
        Ok(a) => a.collect(),
        Err(e) => return Err(iq_lobby::join_failed(&shown, &e.to_string())),
    };
    let mut last = String::from("no address");
    for a in addrs {
        match TcpStream::connect_timeout(&a, wait) {
            Ok(s) => {
                let _ = s.shutdown(std::net::Shutdown::Both);
                return Ok(());
            }
            Err(e) => last = e.to_string(),
        }
    }
    Err(iq_lobby::join_failed(&shown, &last))
}

pub fn tcp_game(game: &str) -> bool {
    matches!(game, "poker" | "pokeriq" | "kramnikchess" | "chess" | "go" | "bridge" | "bridgeiq")
}

