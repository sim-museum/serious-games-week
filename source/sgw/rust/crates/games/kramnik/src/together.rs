// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::net::DEFAULT_PORT;
use crate::rules::{Board, Color, Kind};
use indexmap::IndexMap;
use iq_sgwplay::beacon::{self, Beacon};
use iq_sgwplay::discovery::parse_address;
use iq_sgwplay::local::{ChildRole, child_role};
use iq_sgwplay::seats::{KEYBOARD, Plan, Rules, Seat, plan_from_env};
use serde_json::{Map, Value, json};
use std::time::Duration;

pub const COLOURS: [&str; 2] = ["w", "b"];

pub fn rules() -> Rules {
    iq_sgwplay::seats::require_names(Rules { max_here: 2, layout: "either".into(), one_device_per_seat: true, watchers: true, host_watch: true, ..Rules::new("kramnikchess", "Kramnik chess", &["White", "Black"], DEFAULT_PORT as i64) })
}

pub fn step(name: &str) -> Option<(i32, i32)> {
    Some(match name {
        "up" => (0, -1),
        "down" => (0, 1),
        "left" => (-1, 0),
        "right" => (1, 0),
        _ => return None,
    })
}

fn colour_of_index(i: i64) -> &'static str {
    COLOURS[i as usize]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadColour {
    W,
    B,
    Net,
}

impl PadColour {
    pub fn text(self) -> &'static str {
        match self {
            PadColour::W => "w",
            PadColour::B => "b",
            PadColour::Net => "net",
        }
    }
    fn of(s: &str) -> PadColour {
        match s {
            "w" => PadColour::W,
            "b" => PadColour::B,
            _ => PadColour::Net,
        }
    }
}

fn color_of(s: &str) -> Color {
    if s == "w" { Color::W } else { Color::B }
}

pub trait TogetherHost {
    fn my_name(&self) -> String;
    fn start_joining(&mut self, name: &str, host: Option<&str>, port: Option<i64>, password: &str);
    fn start_hosting(&mut self, name: &str, port: i64, colour: &str, password: &str, address: Option<&str>) -> bool;
    fn link_port(&self) -> i64;
    fn has_link(&self) -> bool;
    fn leave_network(&mut self);
    fn pad_available(&self, path: &str) -> bool;
    fn add_driver(&mut self, path: &str, colour: &str);
    fn detach_driver(&mut self, path: &str);
    fn pad_key(&mut self);
    fn hide_pad_key(&mut self);
    fn pad_key_pressed(&mut self, name: &str);
    fn stop_players(&mut self);
    fn start_player(&mut self, seat: &Seat, host: &str, port: i64, token: &str);
    fn set_note(&mut self, text: &str);
    fn render(&mut self);
    fn set_mode(&mut self, mode: &str);
    fn set_side(&mut self, colour: &str);
    fn new_game(&mut self);
    fn orient(&self) -> Color;
    fn game_turn(&self) -> Color;
    fn game_human(&self) -> Color;
    fn game_over(&self) -> bool;
    fn board(&self) -> Board;
    fn on_square(&mut self, i: usize, by: &str);
    fn clear_selection(&mut self);
    fn pad_cursor_changed(&mut self, _cursor: Option<(usize, bool)>) {}
    fn place_on_screen(&mut self, _screen: i64) {}
    fn watch_host(&mut self) {}
}

#[derive(Debug, Default)]
pub struct Together {
    pub drivers: Vec<(String, PadColour)>,
    pub cursor: IndexMap<Color, usize>,
    pub mouse_colour: Option<&'static str>,
    pub local_net: bool,
    pub screens_key_shown: bool,
}

impl Together {
    pub fn new() -> Together {
        Together::default()
    }

    pub fn reset(&mut self, host: &mut dyn TogetherHost) {
        for (path, _c) in std::mem::take(&mut self.drivers) {
            host.detach_driver(&path);
        }
        self.cursor.clear();
        self.mouse_colour = None;
        if self.screens_key_shown {
            host.hide_pad_key();
        }
        host.stop_players();
        self.local_net = false;
        if host.has_link() {
            host.leave_network();
        }
    }

    fn seat_name(host: &dyn TogetherHost, s: &Seat) -> String {
        if s.device == KEYBOARD {
            if s.name.is_empty() { host.my_name() } else { s.name.clone() }
        } else if s.name.is_empty() {
            "Pad player".to_string()
        } else {
            s.name.clone()
        }
    }

    pub fn apply_plan(&mut self, host: &mut dyn TogetherHost, plan: &Plan, token: &dyn Fn() -> String) {
        self.reset(host);
        if plan.mode == "join" {
            let (h, p) = parse_address(&plan.address, rules().port);
            let name = if plan.name.is_empty() { host.my_name() } else { plan.name.clone() };
            host.start_joining(&name, h.as_deref(), p, &plan.password);
            return;
        }
        let here = plan.here();
        if plan.mode == "host" {
            let Some(seat) = here.first() else { return };
            let port = if plan.port != 0 { plan.port } else { rules().port };
            let name = Self::seat_name(host, seat);
            if !host.start_hosting(&name, port, colour_of_index(seat.index), &plan.password, None) {
                return;
            }
            self.attach_pads(host, &[(*seat).clone()], true);
            return;
        }
        let children = plan.child_seats();
        if let Some(other) = children.first() {
            let main = plan.main_seat().expect("a main seat when there are children");
            let tok = token();
            self.local_net = true;
            let name = Self::seat_name(host, main);
            if !host.start_hosting(&name, 0, colour_of_index(main.index), &tok, Some("127.0.0.1")) {
                return;
            }
            self.attach_pads(host, &[main.clone()], true);
            host.place_on_screen(main.screen);
            let mut other = (*other).clone();
            other.name = Self::seat_name(host, &other);
            let port = host.link_port();
            host.start_player(&other, "127.0.0.1", port, &tok);
            host.set_note(&format!("The second player's board opens on monitor {}.", other.screen + 1));
            host.render();
            return;
        }
        if here.len() == 2 {
            host.set_mode("human");
            self.mouse_colour = here.iter().find(|s| s.device == KEYBOARD).map(|s| colour_of_index(s.index));
        } else {
            host.set_mode("ai");
            host.set_side(colour_of_index(here[0].index));
        }
        let owned: Vec<Seat> = here.iter().map(|s| (*s).clone()).collect();
        self.attach_pads(host, &owned, false);
        host.new_game();
    }

    pub fn attach_pads(&mut self, host: &mut dyn TogetherHost, seats: &[Seat], net: bool) {
        for s in seats {
            if s.device == KEYBOARD {
                continue;
            }
            if !host.pad_available(&s.device) {
                continue;
            }
            let colour = if net { PadColour::Net } else { PadColour::of(colour_of_index(s.index)) };
            host.add_driver(&s.device, colour.text());
            self.drivers.push((s.device.clone(), colour));
            self.screens_key_shown = true;
            host.pad_key();
        }
        host.render();
    }

    pub fn pad_colour(host: &dyn TogetherHost, colour: PadColour) -> Color {
        match colour {
            PadColour::Net => host.game_human(),
            PadColour::W => Color::W,
            PadColour::B => Color::B,
        }
    }

    pub fn pad_home(host: &dyn TogetherHost, colour: Color) -> usize {
        let b = host.board();
        for (i, p) in b.iter().enumerate() {
            if matches!(p, Some(p) if p.color == colour && p.kind == Kind::K) {
                return i;
            }
        }
        if colour == Color::W { 4 } else { 60 }
    }

    pub fn rc(i: usize, orient: Color) -> (i32, i32) {
        let (r, c) = ((i >> 3) as i32, (i & 7) as i32);
        if orient == Color::W { (c, r) } else { (7 - c, 7 - r) }
    }

    pub fn sq(dc: i32, dr: i32, orient: Color) -> usize {
        let (r, c) = if orient == Color::W { (dr, dc) } else { (7 - dr, 7 - dc) };
        (r * 8 + c) as usize
    }

    pub fn pad_key_press(&mut self, host: &mut dyn TogetherHost, colour: PadColour, name: &str, repeat: bool) -> bool {
        host.pad_key();
        self.screens_key_shown = true;
        host.pad_key_pressed(name);
        self.pad_press(host, colour, name, repeat)
    }

    pub fn pad_press(&mut self, host: &mut dyn TogetherHost, colour: PadColour, name: &str, repeat: bool) -> bool {
        let c = Self::pad_colour(host, colour);
        if let Some((sx, sy)) = step(name) {
            let i = match self.cursor.get(&c) {
                Some(&i) => i,
                None => Self::pad_home(host, c),
            };
            let orient = host.orient();
            let (dc, dr) = Self::rc(i, orient);
            let (dc, dr) = ((dc + sx).clamp(0, 7), (dr + sy).clamp(0, 7));
            self.cursor.insert(c, Self::sq(dc, dr, orient));
            host.render();
            return true;
        }
        if name == "a" && !repeat {
            if host.game_turn() != c {
                return true;
            }
            let Some(&i) = self.cursor.get(&c) else {
                self.cursor.insert(c, Self::pad_home(host, c));
                host.render();
                return true;
            };
            host.on_square(i, if c == Color::W { "w" } else { "b" });
            return true;
        }
        if name == "b" {
            host.clear_selection();
            host.render();
            return true;
        }
        false
    }

    pub fn pad_show(&mut self, host: &mut dyn TogetherHost) -> Option<(usize, bool)> {
        let colours: Vec<Color> = self.drivers.iter().map(|(_, c)| Self::pad_colour(host, *c)).collect();
        if colours.is_empty() {
            host.pad_cursor_changed(None);
            return None;
        }
        let turn = host.game_turn();
        let c = if colours.contains(&turn) { turn } else { colours[0] };
        if !self.cursor.contains_key(&c) {
            let home = Self::pad_home(host, c);
            self.cursor.insert(c, home);
        }
        let out = (self.cursor[&c], c == turn && !host.game_over());
        host.pad_cursor_changed(Some(out));
        Some(out)
    }

    pub fn mouse_may_move(&self, host: &dyn TogetherHost, by: Option<&str>) -> bool {
        by.is_some() || self.mouse_colour.is_none() || Some(host.game_turn()) == self.mouse_colour.map(color_of)
    }
}

pub fn start_child(t: &mut Together, host: &mut dyn TogetherHost) -> bool {
    start_child_with(t, host, child_role(DEFAULT_PORT as i64))
}

pub fn start_child_with(t: &mut Together, host: &mut dyn TogetherHost, role: Option<ChildRole>) -> bool {
    let Some(role) = role else { return false };
    host.place_on_screen(role.screen);
    let name = if role.name.is_empty() { "Pad player".to_string() } else { role.name.clone() };
    host.start_joining(&name, Some(&role.host), Some(role.port), &role.password);
    if !role.pad.is_empty() && host.pad_available(&role.pad) {
        host.add_driver(&role.pad, "net");
        t.drivers.push((role.pad.clone(), PadColour::Net));
        t.screens_key_shown = true;
        host.pad_key();
    }
    host.watch_host();
    true
}

#[derive(Clone, Debug, PartialEq)]
pub enum StartAction {
    ApplyPlan(Plan),
    OpenLobby,
    Nothing,
}

pub fn lobby_on_start() -> StartAction {
    lobby_on_start_with(plan_from_env(), std::env::var("SGW_LOBBY").map_or(false, |v| !v.is_empty()))
}

pub fn lobby_on_start_with(plan: Option<Plan>, lobby_env: bool) -> StartAction {
    match plan {
        Some(p) => StartAction::ApplyPlan(p),
        None if lobby_env => StartAction::OpenLobby,
        None => StartAction::Nothing,
    }
}

pub fn beacon_targets() -> Vec<String> {
    beacon::broadcast_addresses(&[])
}

pub fn announce_info(title: &str, max_players: i64, version: &str) -> Map<String, Value> {
    json!({"title": title, "seats": max_players, "free": 1, "joined": 1, "version": version}).as_object().unwrap().clone()
}

#[derive(Default)]
pub struct LanAnnouncer {
    proc: Option<Beacon>,
    pub colours: Vec<String>,
    pub locked: bool,
}

impl LanAnnouncer {
    pub fn new() -> LanAnnouncer {
        LanAnnouncer::default()
    }

    pub fn start(&mut self, port: i64, title: &str, name: &str, max_players: i64, version: &str) -> std::io::Result<()> {
        self.start_to(port, title, name, max_players, version, beacon_targets(), beacon::PORT, Duration::from_secs(1))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn start_to(&mut self, port: i64, title: &str, name: &str, max_players: i64, version: &str, dests: Vec<String>, dest_port: u16, every: Duration) -> std::io::Result<()> {
        self.stop();
        let (title, version) = (title.to_string(), version.to_string());
        let colours = self.colours.clone();
        let locked = self.locked;
        let info = move || {
            let mut m = announce_info(&title, max_players, &version);
            if locked {
                m.insert("locked".into(), json!(true));
            }
            if !colours.is_empty() {
                m.insert("colours".into(), json!(colours));
            }
            m
        };
        self.proc = Some(Beacon::start(&rules().game, name, port, Some(Box::new(info)), dests, dest_port, every)?);
        Ok(())
    }

    pub fn stop(&mut self) {
        if let Some(mut b) = self.proc.take() {
            b.stop();
        }
    }

    pub fn running(&self) -> bool {
        self.proc.as_ref().map_or(false, |b| b.running())
    }
}

#[cfg(test)]
mod beacon_target_tests {
    #[test]
    fn chess_beacon_reaches_each_networks_own_broadcast() {
        let t = super::beacon_targets();
        assert!(t.contains(&"255.255.255.255".to_string()) && t.contains(&"127.0.0.1".to_string()), "{t:?}");
        let brd = iq_sgwplay::beacon::local_broadcasts();
        for b in &brd {
            assert!(t.contains(b), "per-network broadcast {b} missing from {t:?}");
        }
        eprintln!("chess beacon targets: {t:?} (per-network: {brd:?})");
    }
}
