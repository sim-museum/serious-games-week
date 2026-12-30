// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::data::{self, Mission};

pub const BOB_BOOT_FRONTEND: &str = "BOB_BOOT_FRONTEND";
pub const BOB_QM_INDEX: &str = "BOB_QM_INDEX";
pub const BOB_QM_SIDE: &str = "BOB_QM_SIDE";
pub const BOB_QM_ACTYPE: &str = "BOB_QM_ACTYPE";
pub const BOB_QM_TARGET: &str = "BOB_QM_TARGET";
pub const BOB_QM_TIME: &str = "BOB_QM_TIME";
pub const BOB_QM_WEATHER: &str = "BOB_QM_WEATHER";

pub const BOB_FRONTEND: &str = "BOB_FRONTEND";
pub const BOB_CONFIGSCREEN: &str = "BOB_CONFIGSCREEN";
pub const BOB_LOAD_GO: &str = "BOB_LOAD_GO";
pub const BOB_SAVE_NAME: &str = "BOB_SAVE_NAME";
pub const LOAD_GO_PAINTS: &str = "30";

pub const BOB_START: &str = "BOB_START";
pub const BOB_REPLAY_FILE: &str = "BOB_REPLAY_FILE";
pub const BOB_SIDE: &str = "BOB_SIDE";
pub const BOB_ROLE: &str = "BOB_ROLE";
pub const BOB_CAMP_PHASE: &str = "BOB_CAMP_PHASE";
pub const BOB_PILOT_NAME: &str = "BOB_PILOT_NAME";
pub const BOB_CAMP_NAME: &str = "BOB_CAMP_NAME";
pub const BOB_PREFS: &str = "BOB_PREFS";
pub const BOB_JOY: &str = "BOB_JOY";
pub const BOB_LIVE_REPLAYLAB: &str = "BOB_LIVE_REPLAYLAB";
pub const BOB_RECORD_FLIGHTS: &str = "BOB_RECORD_FLIGHTS";

pub const CAMPAIGN_HOOKS_IN_BOB: bool = true;

pub fn hooks_present(get: &dyn Fn(&str) -> Option<String>) -> bool {
    match get("BOB_LAUNCHER_HOOKS").as_deref() {
        Some("1") => true,
        Some("0") => false,
        _ => CAMPAIGN_HOOKS_IN_BOB,
    }
}

pub type Env = Vec<(String, String)>;

fn kv(k: &str, v: impl Into<String>) -> (String, String) {
    (k.to_string(), v.into())
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Quick {
    pub mission: usize,
    pub side: usize,
    pub aircraft: usize,
    pub airfield: usize,
    pub time: usize,
    pub weather: usize,
}

impl Quick {
    pub fn effective_side(&self, missions: &[Mission]) -> u8 {
        match self.side {
            1 => 0,
            2 => 1,
            _ => missions.get(self.mission).map_or(0, |m| m.side),
        }
    }
}

pub fn aircraft_for(side: u8) -> &'static [(&'static str, u32)] {
    if side == 0 { &data::AIRCRAFT_RAF } else { &data::AIRCRAFT_LUFTWAFFE }
}

pub fn airfields_for(side: u8) -> &'static [(&'static str, u32)] {
    if side == 0 { &data::AIRFIELDS_RAF } else { &data::AIRFIELDS_LUFTWAFFE }
}

pub fn quick_env(q: &Quick, missions: &[Mission]) -> Env {
    let mut e = vec![kv(BOB_START, "quick")];
    let idx = missions.get(q.mission).map_or(0, |m| m.idx);
    e.push(kv(BOB_QM_INDEX, idx.to_string()));
    if q.side != 0 {
        e.push(kv(BOB_QM_SIDE, (q.side - 1).to_string()));
    }
    let side = q.effective_side(missions);
    if let Some((_, v)) = q.aircraft.checked_sub(1).and_then(|i| aircraft_for(side).get(i)) {
        e.push(kv(BOB_QM_ACTYPE, v.to_string()));
    }
    if let Some((_, v)) = q.airfield.checked_sub(1).and_then(|i| airfields_for(side).get(i)) {
        e.push(kv(BOB_QM_TARGET, format!("0x{v:x}")));
    }
    if let Some((_, v)) = q.time.checked_sub(1).and_then(|i| data::TIMES.get(i)) {
        e.push(kv(BOB_QM_TIME, v.to_string()));
    }
    if let Some((_, v)) = q.weather.checked_sub(1).and_then(|i| data::WEATHER.get(i)) {
        e.push(kv(BOB_QM_WEATHER, v.to_string()));
    }
    e
}

#[derive(Clone, Debug, PartialEq)]
pub struct Campaign {
    pub side: u8,
    pub commander: bool,
    pub phase: u8,
    pub pilot: String,
    pub name: String,
}

impl Default for Campaign {
    fn default() -> Self {
        Campaign { side: 0, commander: true, phase: 0, pilot: String::new(), name: "Battle of Britain".into() }
    }
}

pub fn campaign_env(c: &Campaign, prefs: &std::path::Path, joy: &str) -> Env {
    let mut e = vec![
        kv(BOB_START, "campaign"),
        kv(BOB_SIDE, c.side.to_string()),
        kv(BOB_ROLE, if c.commander { "commander" } else { "pilot" }),
        kv(BOB_CAMP_PHASE, c.phase.min(3).to_string()),
        kv("BOB_CAMP_AUTOSCRAMBLE", "1"),
    ];
    if !c.pilot.trim().is_empty() {
        e.push(kv(BOB_PILOT_NAME, c.pilot.trim().chars().take(20).collect::<String>()));
    }
    if !c.name.trim().is_empty() {
        e.push(kv(BOB_CAMP_NAME, c.name.trim()));
    }
    e.push(kv(BOB_PREFS, prefs.to_string_lossy()));
    push_joy(&mut e, joy);
    e
}

pub fn load_env(file_name: &str, prefs: &std::path::Path, joy: &str) -> Env {
    let mut e = vec![
        kv(BOB_START, "load"),
        kv(BOB_SAVE_NAME, file_name),
        kv(BOB_PREFS, prefs.to_string_lossy()),
    ];
    push_joy(&mut e, joy);
    e
}

pub fn replay_env(file_name: &str, prefs: &std::path::Path, joy: &str) -> Env {
    let mut e = vec![kv(BOB_START, "replay"), kv(BOB_REPLAY_FILE, file_name), kv(BOB_PREFS, prefs.to_string_lossy())];
    push_joy(&mut e, joy);
    e
}

pub fn push_display(e: &mut Env, prefs: &crate::settings::Prefs) {
    if prefs.get("gfx_fullscreen") == "0" {
        e.push(kv("BOB_NO_FULLSCREEN", "1"));
    }
    push_live_replaylab(e, prefs);
}

pub fn push_live_replaylab(e: &mut Env, prefs: &crate::settings::Prefs) {
    let v = match prefs.get(crate::settings::LIVE_REPLAYLAB) {
        "on" => "1",
        "off" => "0",
        _ => "auto",
    };
    e.push(kv(BOB_LIVE_REPLAYLAB, v));
    e.push(kv(BOB_RECORD_FLIGHTS, if prefs.get(crate::settings::RECORD_FLIGHTS) == "off" { "0" } else { "1" }));
    if prefs.get(crate::settings::DEBRIEF_ANALYSE) == "off" {
        e.push(kv("BOB_DEBRIEF_ANALYSE", "0"));
    }
}

pub fn push_joy(e: &mut Env, joy: &str) {
    if !joy.is_empty() {
        e.push(kv(BOB_JOY, joy));
    }
}

pub fn with_common(mut e: Env, prefs: &std::path::Path, joy: &str) -> Env {
    e.push(kv(BOB_PREFS, prefs.to_string_lossy()));
    push_joy(&mut e, joy);
    e
}

