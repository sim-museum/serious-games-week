// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    Tcp,
    UltimateUdp,
    FlightUdp,
    PlainUdp,
}

impl Probe {
    pub fn udp(self) -> bool {
        self != Probe::Tcp
    }
    pub fn words(self) -> &'static str {
        if self.udp() { "UDP" } else { "TCP" }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GamePort {
    pub code: &'static str,
    pub port: u16,
    pub probe: Probe,
}

impl GamePort {
    pub fn title(&self) -> &'static str {
        crate::week::WEEK.iter().find(|d| d.code == self.code).map(|d| d.title()).unwrap_or(self.code)
    }
}

pub const BRIDGE_PORT: u16 = 7777;
pub const ULTIMATE_PORT: u16 = 47070;

pub const GAMES: [GamePort; 7] = [
    GamePort { code: "MON", port: poker::net::protocol::DEFAULT_PORT, probe: Probe::Tcp },
    GamePort { code: "TUE", port: ULTIMATE_PORT, probe: Probe::UltimateUdp },
    GamePort { code: "WED", port: kramnik::net::DEFAULT_PORT, probe: Probe::Tcp },
    GamePort { code: "THU", port: go::netplay::DEFAULT_PORT, probe: Probe::Tcp },
    GamePort { code: "FRI", port: BRIDGE_PORT, probe: Probe::Tcp },
    GamePort { code: "SAT", port: racer_net::codec::DEFAULT_PORT, probe: Probe::PlainUdp },
    GamePort { code: "SUN", port: bob::BOB_PORT as u16, probe: Probe::FlightUdp },
];

pub fn port_of_day(i: usize) -> Option<i64> {
    GAMES.get(i).map(|g| g.port as i64)
}

pub fn game_on(port: u16) -> Option<&'static GamePort> {
    GAMES.iter().find(|g| g.port == port)
}

