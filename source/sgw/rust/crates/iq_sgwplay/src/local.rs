// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::discovery::parse_address;
use crate::py_int;

#[derive(Clone, Debug, PartialEq)]
pub struct ChildRole {
    pub host: String,
    pub port: i64,
    pub seat: i64,
    pub screen: i64,
    pub pad: String,
    pub name: String,
    pub password: String,
    pub colour: String,
}

pub fn child_role(default_port: i64) -> Option<ChildRole> {
    child_role_with(&|k| std::env::var(k).ok(), default_port)
}

pub fn child_role_with(get: &dyn Fn(&str) -> Option<String>, default_port: i64) -> Option<ChildRole> {
    if get("SGW_CHILD").map_or(true, |v| v.is_empty()) {
        return None;
    }
    let (host, port) = parse_address(&get("SGW_JOIN").unwrap_or_default(), default_port);
    let num = |key: &str, default: i64| get(key).and_then(|v| py_int(&v)).unwrap_or(default);
    Some(ChildRole {
        host: host.filter(|h| !h.is_empty()).unwrap_or_else(|| "127.0.0.1".into()),
        port: port.filter(|p| *p != 0).unwrap_or(default_port),
        seat: num("SGW_SEAT", -1),
        screen: num("SGW_SCREEN", 0),
        pad: get("SGW_PAD").unwrap_or_default(),
        name: get("SGW_NAME").unwrap_or_default(),
        password: get("SGW_PASSWORD").unwrap_or_default(),
        colour: get("SGW_COLOUR").unwrap_or_default(),
    })
}

pub fn copy_env(seat: &crate::seats::Seat, host: &str, port: i64, token: &str) -> Vec<(String, String)> {
    let mut v = vec![
        ("SGW_CHILD".to_string(), "1".to_string()),
        ("SGW_JOIN".to_string(), format!("{host}:{port}")),
        ("SGW_SEAT".to_string(), seat.index.to_string()),
        ("SGW_SCREEN".to_string(), seat.screen.to_string()),
        ("SGW_NAME".to_string(), seat.name.clone()),
        ("SGW_PASSWORD".to_string(), token.to_string()),
    ];
    if !seat.colour.is_empty() {
        v.push(("SGW_COLOUR".to_string(), seat.colour.clone()));
    }
    if !seat.device.is_empty() && seat.device != crate::seats::KEYBOARD {
        v.push(("SGW_PAD".to_string(), seat.device.clone()));
    }
    v.extend(crate::sound::env_for(&seat.sound));
    v
}

pub const ROOM_ENV: &str = "SGW_ROOM";

pub fn added_in_room() -> bool {
    added_in_room_with(&|k| std::env::var(k).ok())
}

pub fn added_in_room_with(get: &dyn Fn(&str) -> Option<String>) -> bool {
    get(ROOM_ENV).is_some_and(|v| !v.is_empty() && v != "0")
}

pub fn add_env(device: &str, screen: i64, name: &str, colour: &str, host: &str, port: i64, password: &str) -> Vec<(String, String)> {
    let mut seat = crate::seats::Seat::with(-1, "here", device, screen);
    seat.name = name.to_string();
    seat.colour = colour.to_string();
    let mut v = copy_env(&seat, host, port, password);
    v.push((ROOM_ENV.to_string(), "1".to_string()));
    v.push(crate::windows_here::Tile { windows: 2, slot: 0, on_monitor: 1 }.to_env());
    v
}

pub fn join_together_envs(extra: &[crate::seats::Seat], host: &str, port: i64, password: &str, stable: &mut dyn FnMut(&str) -> String) -> Vec<Vec<(String, String)>> {
    extra
        .iter()
        .filter(|s| s.kind == "here" || s.kind == "watch")
        .map(|s| {
            let mut env = add_env(&stable(&s.device), s.screen, &s.name, &s.colour, host, port, password);
            if s.kind == "watch" {
                env.push((WATCH_ENV.to_string(), "1".to_string()));
            }
            env
        })
        .collect()
}

pub const WATCH_ENV: &str = "SGW_WATCH";

pub fn watch_copy() -> bool {
    watch_copy_with(&|k| std::env::var(k).ok())
}

pub fn watch_copy_with(get: &dyn Fn(&str) -> Option<String>) -> bool {
    get(WATCH_ENV).is_some_and(|v| !v.is_empty() && v != "0")
}

pub fn per_pc_limit(rules: &crate::seats::Rules) -> usize {
    rules.max_here.min(rules.seat_names.len()).max(1)
}

pub fn room_add_limit(add: &mut iq_lobby::AddHere, rules: &crate::seats::Rules, here: usize) {
    add.limit = per_pc_limit(rules);
    add.here = here.max(1);
    add.limit_note = crate::lobby::per_pc_cap(add.limit, &rules.title);
}

pub fn free_devices(pads: &[crate::pads::PadInfo], taken: &[String]) -> Vec<(String, String)> {
    (0..pads.len()).filter(|&i| !taken.contains(&pads[i].path)).map(|i| (pads[i].path.clone(), crate::pads::label(i, pads))).collect()
}

pub fn monitor_names() -> Vec<String> {
    let v = crate::screens::labels();
    if v.is_empty() { vec!["Monitor 1".to_string()] } else { v }
}

pub fn spawn_copy(game_arg: &str, env: &[(String, String)]) -> std::io::Result<std::process::Child> {
    let exe = std::env::current_exe()?;
    let mut cmd = std::process::Command::new(exe);
    cmd.arg(game_arg);
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.spawn()
}

pub fn is_child() -> bool {
    std::env::var("SGW_CHILD").map_or(false, |v| !v.is_empty())
}

#[cfg(test)]
mod copy_tests {
    use super::*;
    use crate::seats::Seat;

    #[test]
    fn an_added_player_joins_any_free_seat() {
        let env = add_env("evdev:/dev/input/by-id/pad", 1, "Ed", "", "my-desk", 47820, "fish");
        let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        let r = child_role_with(&get, 1).unwrap();
        assert_eq!((r.host.as_str(), r.port, r.seat, r.screen, r.pad.as_str(), r.name.as_str(), r.password.as_str()), ("my-desk", 47820, -1, 1, "evdev:/dev/input/by-id/pad", "Ed", "fish"));
        assert!(added_in_room_with(&get) && !added_in_room_with(&|_| None));
    }

    #[test]
    fn this_pcs_players_join_together() {
        let mut bo = Seat::with(-1, "here", "gilrs:1", 1);
        bo.name = "Bo".into();
        bo.colour = "green".into();
        let envs = join_together_envs(&[bo], "my-desk", 47820, "fish", &mut |d: &str| d.replace("gilrs:1", "evdev:/dev/input/by-id/pad"));
        assert_eq!(envs.len(), 1);
        let get = |k: &str| envs[0].iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        let r = child_role_with(&get, 1).unwrap();
        assert_eq!((r.host.as_str(), r.port, r.seat, r.screen, r.pad.as_str(), r.name.as_str(), r.colour.as_str(), r.password.as_str()), ("my-desk", 47820, -1, 1, "evdev:/dev/input/by-id/pad", "Bo", "green", "fish"));
        assert!(added_in_room_with(&get), "a guest of the room, picking a free seat there");
        assert!(!watch_copy_with(&get));
    }

    #[test]
    fn this_pcs_watchers_join_to_watch() {
        let mut cy = Seat::with(-1, "watch", "gilrs:2", 1);
        cy.name = "Cy".into();
        let ai = Seat::with(-1, "ai", "", 0);
        let envs = join_together_envs(&[cy, ai], "127.0.0.1", 47830, "", &mut |d: &str| d.to_string());
        assert_eq!(envs.len(), 1, "only people get a window");
        let get = |k: &str| envs[0].iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        let r = child_role_with(&get, 1).unwrap();
        assert!(watch_copy_with(&get) && added_in_room_with(&get));
        assert_eq!((r.name.as_str(), r.pad.as_str()), ("Cy", "gilrs:2"));
    }

    #[test]
    fn a_copy_reads_back_what_the_host_gave_it() {
        let mut seat = Seat::with(2, "here", "gilrs:1", 1);
        seat.name = "Ann".into();
        seat.colour = "sky".into();
        let env = copy_env(&seat, "127.0.0.1", 40123, "abc");
        let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        let r = child_role_with(&get, 7779).unwrap();
        assert_eq!(r.colour, "sky");
        assert_eq!((r.host.as_str(), r.port, r.seat, r.screen, r.pad.as_str(), r.name.as_str(), r.password.as_str()), ("127.0.0.1", 40123, 2, 1, "gilrs:1", "Ann", "abc"));
        let k = copy_env(&Seat::with(1, "here", crate::seats::KEYBOARD, 0), "127.0.0.1", 1, "t");
        assert!(!k.iter().any(|(a, _)| a == "SGW_PAD"));
    }
}
