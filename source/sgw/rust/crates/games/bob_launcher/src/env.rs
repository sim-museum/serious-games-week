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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn a_game_replay_starts_the_playback_by_its_file_name() {
        let e = replay_env("Raid.cam", Path::new("/p/prefs.txt"), "");
        assert_eq!(get(&e, "BOB_START"), Some("replay"));
        assert_eq!(get(&e, "BOB_REPLAY_FILE"), Some("Raid.cam"));
        assert_eq!(get(&e, "BOB_PREFS"), Some("/p/prefs.txt"));
    }

    fn get<'a>(e: &'a Env, k: &str) -> Option<&'a str> {
        e.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str())
    }

    #[test]
    fn a_quick_mission_with_nothing_chosen_sets_only_the_start_and_the_index() {
        let m = data::builtin_missions();
        let e = quick_env(&Quick { mission: 12, ..Quick::default() }, &m);
        assert_eq!(e, vec![kv("BOB_START", "quick"), kv("BOB_QM_INDEX", "12")]);
        assert_eq!(get(&e, "BOB_BOOT_FRONTEND"), None, "the test boot exits at the end of the flight: no debrief (item 21)");
    }

    #[test]
    fn a_quick_mission_with_every_choice_sets_each_qm_value() {
        let m = data::builtin_missions();
        let q = Quick { mission: 12, side: 1, aircraft: 3, airfield: 5, time: 4, weather: 3 };
        let e = quick_env(&q, &m);
        assert_eq!(get(&e, "BOB_START"), Some("quick"));
        assert_eq!(get(&e, "BOB_QM_INDEX"), Some("12"));
        assert_eq!(get(&e, "BOB_QM_SIDE"), Some("0"));
        assert_eq!(get(&e, "BOB_QM_ACTYPE"), Some("2"), "Hurricane I");
        assert_eq!(get(&e, "BOB_QM_TARGET"), Some("0x3378"), "North Weald");
        assert_eq!(get(&e, "BOB_QM_TIME"), Some("3"));
        assert_eq!(get(&e, "BOB_QM_WEATHER"), Some("3"), "High cloud");
    }

    #[test]
    fn every_engine_weather_is_offered_once() {
        let mut v: Vec<u32> = data::WEATHER.iter().map(|w| w.1).collect();
        v.sort();
        assert_eq!(v, (0..=6).collect::<Vec<u32>>());
        for (i, w) in data::WEATHER.iter().enumerate() {
            let q = Quick { mission: 12, weather: i + 1, ..Default::default() };
            assert_eq!(get(&quick_env(&q, &data::builtin_missions()), "BOB_QM_WEATHER"), Some(w.1.to_string().as_str()), "{}", w.0);
        }
    }

    #[test]
    fn the_aircraft_list_follows_the_side_flown() {
        let m = data::builtin_missions();
        let e = quick_env(&Quick { mission: 15, aircraft: 1, ..Quick::default() }, &m);
        assert_eq!(get(&e, "BOB_QM_ACTYPE"), Some("6"));
        let e = quick_env(&Quick { mission: 15, side: 1, aircraft: 1, ..Quick::default() }, &m);
        assert_eq!((get(&e, "BOB_QM_SIDE"), get(&e, "BOB_QM_ACTYPE")), (Some("0"), Some("0")));
    }

    #[test]
    fn a_campaign_start_sets_the_hook_names() {
        let c = Campaign { side: 1, commander: true, phase: 2, pilot: " Hans ".into(), name: "Adler".into() };
        let e = campaign_env(&c, Path::new("/cfg/bob_prefs.ini"), "/dev/input/js0");
        assert_eq!(get(&e, "BOB_START"), Some("campaign"));
        assert_eq!(get(&e, "BOB_SIDE"), Some("1"));
        assert_eq!(get(&e, "BOB_ROLE"), Some("commander"));
        assert_eq!(get(&e, "BOB_CAMP_PHASE"), Some("2"));
        assert_eq!(get(&e, "BOB_PILOT_NAME"), Some("Hans"));
        assert_eq!(get(&e, "BOB_CAMP_NAME"), Some("Adler"));
        assert_eq!(get(&e, "BOB_PREFS"), Some("/cfg/bob_prefs.ini"));
        assert_eq!(get(&e, "BOB_JOY"), Some("/dev/input/js0"));
        assert_eq!(get(&e, "BOB_CAMP_AUTOSCRAMBLE"), Some("1"));
        let e = campaign_env(&Campaign { pilot: String::new(), name: String::new(), ..Campaign::default() }, Path::new("p"), "");
        assert_eq!(get(&e, "BOB_ROLE"), Some("commander"));
        let e = campaign_env(&Campaign { commander: false, pilot: String::new(), name: String::new(), ..Campaign::default() }, Path::new("p"), "");
        assert_eq!(get(&e, "BOB_ROLE"), Some("pilot"));
        assert!(get(&e, "BOB_PILOT_NAME").is_none() && get(&e, "BOB_CAMP_NAME").is_none() && get(&e, "BOB_JOY").is_none());
    }

    #[test]
    fn a_load_start_names_the_file_and_the_engines_present_load_hook() {
        let e = load_env("Auto Save.BSR", Path::new("p"), "");
        assert_eq!(get(&e, "BOB_START"), Some("load"));
        assert_eq!(get(&e, "BOB_SAVE_NAME"), Some("Auto Save.BSR"));
        assert!(get(&e, "BOB_LOAD_GO").is_none() && get(&e, "BOB_CONFIGSCREEN").is_none(), "BOB_START=load replaces the old load route");
    }

    #[test]
    fn the_debrief_analyse_row_is_on_by_default_and_passes_off_on() {
        use crate::settings::{Prefs, DEBRIEF_ANALYSE};
        let mut p = Prefs::default();
        assert_eq!(p.get(DEBRIEF_ANALYSE), "on");
        let mut e = vec![];
        push_live_replaylab(&mut e, &p);
        assert_eq!(get(&e, "BOB_DEBRIEF_ANALYSE"), None, "default on: nothing set, BoB's own default is on");
        assert!(!p.text().contains(DEBRIEF_ANALYSE), "not a BoB preference: the env carries it");
        p.0.insert(DEBRIEF_ANALYSE.into(), "off".into());
        let mut e = vec![];
        push_live_replaylab(&mut e, &p);
        assert_eq!(get(&e, "BOB_DEBRIEF_ANALYSE"), Some("0"), "off reaches BoB, whose own default is on");
    }

    #[test]
    fn the_replay_lab_row_maps_to_bob_live_replaylab_and_padlock_cloud_rides_in_bob_prefs() {
        use crate::settings::{LIVE_REPLAYLAB, PADLOCK_CLOUD, Prefs};
        let mut p = Prefs::default();
        let mut e = Env::new();
        push_display(&mut e, &p);
        assert_eq!(e, vec![kv("BOB_LIVE_REPLAYLAB", "1"), kv("BOB_RECORD_FLIGHTS", "1")], "default: on (REPLAYLAB-ON-1, CAMPWIN-10), and full screen sets nothing");
        let mut off = p.clone();
        off.0.insert(crate::settings::RECORD_FLIGHTS.into(), "off".into());
        let mut e = Env::new();
        push_display(&mut e, &off);
        assert_eq!(get(&e, "BOB_RECORD_FLIGHTS"), Some("0"), "recording off reaches BoB");
        for (row, env) in [("off", "0"), ("on", "1"), ("auto", "auto")] {
            p.0.insert(LIVE_REPLAYLAB.into(), row.into());
            let mut e = Env::new();
            push_display(&mut e, &p);
            assert_eq!(get(&e, "BOB_LIVE_REPLAYLAB"), Some(env), "{row}");
        }
        p.0.insert(PADLOCK_CLOUD.into(), "off".into());
        let e = campaign_env(&Campaign::default(), Path::new("/cfg/bob_prefs.ini"), "");
        assert_eq!(get(&e, "BOB_PREFS"), Some("/cfg/bob_prefs.ini"));
        assert!(e.iter().all(|(k, _)| !k.contains("PADLOCK")));
        assert!(p.text().contains("gfx.padlockcloud=off\n"));
    }

    #[test]
    fn the_hook_flag_can_be_set_from_the_environment() {
        assert!(hooks_present(&|_| None));
        assert!(!hooks_present(&|k| (k == "BOB_LAUNCHER_HOOKS").then(|| "0".to_string())));
    }
}
