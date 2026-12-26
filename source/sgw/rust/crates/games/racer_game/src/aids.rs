// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_common::aids::{self, AidBoard};
use std::collections::BTreeSet;

pub use racer_net::{AID_AI_DRIVER as AI_DRIVER, AID_AUTO_GEARS as AUTO_GEARS, AID_DEFS as DEFS, AID_RECOVER as RECOVER};

pub const RECOVER_SHOW_S: f64 = 2.0;

pub const RULE_NOTE: &str = "The host has turned aids off";

pub fn tag(id: &str) -> &'static str {
    match id {
        AUTO_GEARS => "auto",
        AI_DRIVER => "AI",
        RECOVER => "Shift+R",
        aids::NOT_TOLD => "?",
        _ => "aid",
    }
}

pub fn clock(t: f64) -> String {
    let d = (t.max(0.0) * 10.0).round() as i64;
    format!("{}:{:02}.{}", d / 600, (d % 600) / 10, d % 10)
}

pub fn moment(lap: i64, t: f64, green_t: f64) -> String {
    if green_t.is_finite() && t >= green_t { format!("lap {}, {}", lap.max(0) + 1, clock(t - green_t)) } else { format!("before the start, {}", clock(t)) }
}

pub struct RaceAids {
    pub board: AidBoard,
    pub me: u8,
    pub host: bool,
    pub rule_off: bool,
    pub silent: bool,
    pub recover_until: f64,
    printed: String,
    last_now: u64,
}

impl RaceAids {
    pub fn new(host: bool, me: u8, rule_off: bool) -> RaceAids {
        let mut board = AidBoard::new(DEFS);
        board.set_host_off(rule_off);
        board.restart(0);
        RaceAids { board, me, host, rule_off, silent: std::env::var("RACER_AIDS_SILENT").is_ok_and(|v| v == "1"), recover_until: f64::NEG_INFINITY, printed: String::new(), last_now: 0 }
    }

    pub fn mine(&self, auto: bool, ai: bool, t: f64) -> BTreeSet<String> {
        let mut s = BTreeSet::new();
        if auto { s.insert(AUTO_GEARS.to_string()); }
        if ai { s.insert(AI_DRIVER.to_string()); }
        if t < self.recover_until { s.insert(RECOVER.to_string()); }
        s
    }

    pub fn tick(&mut self, link: &mut racer_net::NetLink, mine: &BTreeSet<String>, t: f64, moment: &str, people: &[(u8, String, [u8; 3])]) {
        let now = t.max(0.0).floor() as u64;
        self.board.set_moment(now.max(self.last_now), moment);
        self.last_now = now.max(self.last_now);
        if self.silent {
            link.set_my_aids(None);
        } else {
            link.set_my_aids(Some(aids::encode(mine.iter())));
        }
        if self.host {
            link.set_aid_rule(self.rule_off);
        } else if link.heard_aids {
            self.rule_off = link.aid_rule_off;
        }
        self.board.set_host_off(self.rule_off);
        let table = link.aid_table();
        let keys: Vec<String> = people.iter().map(|p| p.0.to_string()).collect();
        let keys: Vec<String> = if !self.host && !self.silent && !link.heard_aids && t < 3.0 { vec![self.me.to_string()] } else { keys };
        let wait = !self.host && !self.silent && !link.heard_aids && t < 3.0;
        for (id, name, colour) in people {
            if wait && *id != self.me { continue; }
            self.board.set_seat(&id.to_string(), name, *colour);
            if *id == self.me {
                self.board.tell(&id.to_string(), Some(mine.clone()));
            } else {
                let told = if self.silent { None } else { table.get(id).cloned().flatten().map(|s| aids::decode(&s)) };
                self.board.tell(&id.to_string(), told);
            }
        }
        let k: Vec<&str> = keys.iter().map(String::as_str).collect();
        self.board.keep_seats(&k);
        let lines = self.strip_lines().join(" | ");
        if lines != self.printed {
            println!("net aids: {lines}");
            self.printed = lines;
        }
    }

    pub fn strip_lines(&self) -> Vec<String> {
        self.board.strip(&self.me.to_string()).into_iter().map(|r| format!("{}: {}", r.name, r.text)).collect()
    }

    pub fn report_text(&self, end_t: f64) -> String {
        let end = end_t.max(0.0).floor() as u64;
        let mut o = String::new();
        if self.board.host_off() { o += "net_aids_rule\taids off for everyone (the host's rule)\n"; }
        for l in self.board.report_lines(end, "seconds") { o += &format!("net_aids\t{l}\n"); }
        for l in self.board.timeline() { o += &format!("net_aids_when\t{}\n", l.text); }
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_moment_is_the_lap_and_the_race_clock() {
        assert_eq!(moment(1, 80.45, 7.0), "lap 2, 1:13.5");
        assert_eq!(moment(0, 3.0, f64::NAN), "before the start, 0:03.0");
        assert_eq!(clock(59.96), "1:00.0");
    }

    #[test]
    fn tags_and_mine() {
        let a = RaceAids::new(true, 1, false);
        let m = a.mine(true, true, 10.0);
        assert_eq!(aids::encode(m.iter()), "ai_driver,auto_gears");
        assert_eq!(tag(AI_DRIVER), "AI");
        assert_eq!(tag(aids::NOT_TOLD), "?");
    }
}
