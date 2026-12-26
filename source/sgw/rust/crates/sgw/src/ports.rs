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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    #[test]
    fn the_table_is_the_week_in_order() {
        for (g, d) in GAMES.iter().zip(crate::week::WEEK.iter()) {
            assert_eq!(g.code, d.code);
        }
        let mut ports: Vec<u16> = GAMES.iter().map(|g| g.port).collect();
        ports.sort();
        ports.dedup();
        assert_eq!(ports.len(), GAMES.len(), "each game its own port: {GAMES:?}");
    }

    #[test]
    fn the_games_of_this_repo_give_their_own_constants() {
        assert_eq!(GAMES[0].port, poker::net::protocol::DEFAULT_PORT);
        assert_eq!(GAMES[0].port as i64, poker_ui::hubapp::DEFAULT_PORT);
        assert_eq!(GAMES[2].port, kramnik::net::DEFAULT_PORT);
        assert_eq!(GAMES[3].port, go::netplay::DEFAULT_PORT);
        assert_eq!(GAMES[3].port, go_ui::net::DEFAULT_PORT);
        assert_eq!(GAMES[5].port, racer_net::codec::DEFAULT_PORT);
        assert_eq!(GAMES[6].port as i64, bob::BOB_PORT);
    }

    #[test]
    fn the_lobby_rules_use_the_table() {
        for i in 0..GAMES.len() {
            let r = crate::suite_lobby::rules_for(i).unwrap();
            assert_eq!(r.port, port_of_day(i).unwrap(), "day {i} ({}): the lobby and the table", GAMES[i].code);
        }
    }

    fn find_above(rel: &str) -> Option<PathBuf> {
        Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join(rel)).find(|p| p.is_file())
    }

    fn default_port_in(src: &Path) -> u16 {
        let text = std::fs::read_to_string(src).unwrap();
        let line = text.lines().find(|l| l.trim_start().starts_with("pub const DEFAULT_PORT:")).unwrap_or_else(|| panic!("no DEFAULT_PORT in {}", src.display()));
        line.split('=').nth(1).unwrap().trim().trim_end_matches(';').trim().parse().unwrap_or_else(|e| panic!("{line:?}: {e}"))
    }

    #[test]
    fn bridge_and_ultimate_match_their_repos() {
        let checks = [
            ("FRI/bridgeIQ/rust/biq_net/src/protocol.rs", BRIDGE_PORT),
            ("FRI/bridgeIQ/rust/biq_ui/src/seating.rs", BRIDGE_PORT),
            ("TUE/ultimate_rust/rust/crates/vu_net/src/lib.rs", ULTIMATE_PORT),
        ];
        for (rel, want) in checks {
            match find_above(rel) {
                Some(p) => assert_eq!(default_port_in(&p), want, "{}", p.display()),
                None => eprintln!("(not here: {rel}; its port is not checked)"),
            }
        }
    }
}
