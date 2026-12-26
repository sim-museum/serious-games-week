// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;

use crate::dev::{PadEvent, PadSource};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeatInput {
    devices: Vec<String>,
}

impl SeatInput {
    pub fn new(devices: &[&str]) -> SeatInput {
        let mut s = SeatInput::default();
        for d in devices {
            s.attach(d);
        }
        s
    }
    pub fn attach(&mut self, device: &str) {
        if !device.is_empty() && device != "keyboard" && !self.devices.iter().any(|d| d == device) {
            self.devices.push(device.to_string());
        }
    }
    pub fn detach(&mut self, device: &str) {
        self.devices.retain(|d| d != device);
    }
    pub fn accepts(&self, e: &PadEvent) -> bool {
        self.accepts_id(&e.pad)
    }
    pub fn accepts_id(&self, id: &str) -> bool {
        self.devices.iter().any(|d| d == id)
    }
    pub fn accepts_from(&self, e: &PadEvent, ids: &mut NodeIds, src: &mut dyn PadSource) -> bool {
        self.accepts(e) || ids.get(src, &e.pad).is_some_and(|n| self.accepts_id(&n))
    }
    pub fn devices(&self) -> &[String] {
        &self.devices
    }
}

#[derive(Clone, Debug, Default)]
pub struct NodeIds(HashMap<String, Option<String>>);

impl NodeIds {
    pub fn get(&mut self, src: &mut dyn PadSource, id: &str) -> Option<String> {
        self.0.entry(id.to_string()).or_insert_with(|| src.node_id(id)).clone()
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

pub fn stable_id(src: &mut dyn PadSource, device: &str) -> String {
    if device.is_empty() || device == "keyboard" {
        return device.to_string();
    }
    src.node_id(device).unwrap_or_else(|| device.to_string())
}

pub fn local_id(src: &mut dyn PadSource, device: &str) -> String {
    if device.is_empty() || device == "keyboard" || src.pads().iter().any(|p| p.path == device) {
        return device.to_string();
    }
    let paths: Vec<String> = src.pads().into_iter().map(|p| p.path).collect();
    paths.into_iter().find(|p| src.node_id(p).as_deref() == Some(device)).unwrap_or_else(|| device.to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Mine,
    Other,
    Free,
}

#[derive(Clone, Debug, Default)]
pub struct PadOwners {
    mine: Vec<String>,
    others: Vec<String>,
    exclusive: bool,
    fixed: bool,
    ids: NodeIds,
}

impl PadOwners {
    pub fn seat(device: &str) -> PadOwners {
        let mut o = PadOwners::default();
        o.set_seat(device);
        o
    }
    pub fn copy(device: &str) -> PadOwners {
        let mut o = PadOwners::seat(device);
        o.fixed = true;
        o
    }
    pub fn set_seat(&mut self, device: &str) {
        self.exclusive = true;
        self.mine.clear();
        self.add_mine(device);
    }
    pub fn add_mine(&mut self, device: &str) {
        if is_pad(device) {
            self.others.retain(|d| d != device);
            if !self.mine.iter().any(|d| d == device) {
                self.mine.push(device.to_string());
            }
        }
    }
    pub fn obey_free_pads(&mut self) {
        self.exclusive = false;
    }
    pub fn give(&mut self, device: &str) {
        if is_pad(device) && !self.others.iter().any(|d| d == device) {
            self.mine.retain(|d| d != device);
            self.others.push(device.to_string());
        }
    }
    pub fn reset(&mut self) {
        if self.fixed {
            self.others.clear();
            self.ids.clear();
        } else {
            *self = PadOwners::default();
        }
    }
    pub fn pads_changed(&mut self) {
        self.ids.clear();
    }
    pub fn exclusive(&self) -> bool {
        self.exclusive
    }
    pub fn mine(&self) -> &[String] {
        &self.mine
    }
    pub fn others(&self) -> &[String] {
        &self.others
    }
    pub fn pad_player(&self) -> bool {
        !self.mine.is_empty()
    }
    pub fn keys_elsewhere(&self) -> bool {
        self.exclusive && self.pad_player()
    }
    fn matches(list: &[String], e: &PadEvent, node: &Option<String>) -> bool {
        list.iter().any(|d| *d == e.pad || node.as_deref() == Some(d.as_str()))
    }
    pub fn owner(&mut self, e: &PadEvent, src: &mut dyn PadSource) -> Owner {
        if self.mine.is_empty() && self.others.is_empty() {
            return Owner::Free;
        }
        let direct = |l: &[String]| l.iter().any(|d| *d == e.pad);
        if direct(&self.mine) {
            return Owner::Mine;
        }
        if direct(&self.others) {
            return Owner::Other;
        }
        let node = self.ids.get(src, &e.pad);
        if Self::matches(&self.mine, e, &node) {
            Owner::Mine
        } else if Self::matches(&self.others, e, &node) {
            Owner::Other
        } else {
            Owner::Free
        }
    }
    pub fn admits(&mut self, e: &PadEvent, src: &mut dyn PadSource, lobby: bool) -> bool {
        match self.owner(e, src) {
            Owner::Mine => true,
            Owner::Other => false,
            Owner::Free => lobby || !self.exclusive,
        }
    }
}

fn is_pad(device: &str) -> bool {
    !device.is_empty() && device != "keyboard"
}

#[derive(Clone, Debug, PartialEq)]
pub struct Routed {
    pub seat: i64,
    pub event: PadEvent,
}

#[derive(Clone, Debug, Default)]
pub struct Router {
    seats: Vec<(i64, String)>,
}

impl Router {
    pub fn new(seats: &[(i64, &str)]) -> Router {
        Router { seats: seats.iter().filter(|(_, d)| !d.is_empty() && *d != "keyboard").map(|(s, d)| (*s, d.to_string())).collect() }
    }
    pub fn route(&self, e: &PadEvent) -> Option<Routed> {
        self.seats.iter().find(|(_, d)| *d == e.pad).map(|(s, _)| Routed { seat: *s, event: e.clone() })
    }
}

pub fn monitor_warning(seats_here: usize, monitors: usize) -> Option<String> {
    (seats_here > monitors.max(1)).then(|| {
        format!("{seats_here} players on this computer but {} monitor{}: each player needs a monitor of their own.", monitors, if monitors == 1 { "" } else { "s" })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(pad: &str) -> PadEvent {
        PadEvent { pad: pad.into(), name: "a".into(), repeat: false }
    }

    #[test]
    fn a_window_obeys_only_its_own_devices() {
        let s = SeatInput::new(&["keyboard", "gilrs:1"]);
        assert!(s.accepts(&ev("gilrs:1")));
        assert!(!s.accepts(&ev("gilrs:0")));
        assert_eq!(s.devices(), ["gilrs:1"]);
    }

    #[test]
    fn a_shared_window_routes_by_device() {
        let r = Router::new(&[(0, "keyboard"), (1, "gilrs:0"), (3, "gilrs:2")]);
        assert_eq!(r.route(&ev("gilrs:2")).map(|x| x.seat), Some(3));
        assert_eq!(r.route(&ev("gilrs:9")), None);
    }

    #[test]
    fn a_window_given_the_node_id_takes_its_pad_under_this_programs_number() {
        let mut src = crate::dev::InjectedPads::new();
        src.plug("gilrs:0", "Xbox 360 Controller");
        src.set_node("gilrs:0", "evdev:/dev/input/by-id/usb-pad-event-joystick");
        src.plug("gilrs:1", "Other pad");
        src.set_node("gilrs:1", "evdev:/dev/input/event20");
        let node = "evdev:/dev/input/by-id/usb-pad-event-joystick";
        assert_eq!(stable_id(&mut src, "gilrs:0"), node);
        assert_eq!(stable_id(&mut src, "keyboard"), "keyboard");
        assert_eq!(stable_id(&mut src, "gilrs:7"), "gilrs:7", "unknown: kept");
        assert_eq!(local_id(&mut src, node), "gilrs:0");
        assert_eq!(local_id(&mut src, "gilrs:1"), "gilrs:1");
        let s = SeatInput::new(&[node]);
        let mut ids = NodeIds::default();
        assert!(s.accepts_from(&ev("gilrs:0"), &mut ids, &mut src));
        assert!(!s.accepts_from(&ev("gilrs:1"), &mut ids, &mut src), "the other pad is not this window's");
        assert!(!s.accepts(&ev("gilrs:0")), "by number alone it would not match");
    }

    fn program(first: &str, second: &str) -> crate::dev::InjectedPads {
        let mut src = crate::dev::InjectedPads::new();
        src.plug(first, "Pad one");
        src.set_node(first, "evdev:/dev/input/by-id/pad-one");
        src.plug(second, "Pad two");
        src.set_node(second, "evdev:/dev/input/by-id/pad-two");
        src
    }

    #[test]
    fn owners_two_windows_each_take_only_their_own_pad() {
        let mut w1 = PadOwners::seat("keyboard");
        w1.give("evdev:/dev/input/by-id/pad-two");
        let mut s1 = program("gilrs:0", "gilrs:1");
        let mut w2 = PadOwners::seat("evdev:/dev/input/by-id/pad-two");
        let mut s2 = program("gilrs:1", "gilrs:0");
        assert_eq!(w1.owner(&ev("gilrs:1"), &mut s1), Owner::Other);
        assert!(!w1.admits(&ev("gilrs:1"), &mut s1, false), "pad two never drives window 1");
        assert!(!w1.admits(&ev("gilrs:1"), &mut s1, true), "not even its lobby");
        assert!(w2.admits(&ev("gilrs:0"), &mut s2, false), "pad two drives window 2");
        assert!(!w1.admits(&ev("gilrs:0"), &mut s1, false));
        assert!(!w2.admits(&ev("gilrs:1"), &mut s2, false));
        assert!(!w1.pad_player() && w2.pad_player() && w2.keys_elsewhere() && !w1.keys_elsewhere());
    }

    #[test]
    fn owners_one_player_here_obeys_every_pad_but_the_given_ones() {
        let mut o = PadOwners::default();
        let mut s = program("gilrs:0", "gilrs:1");
        assert!(o.admits(&ev("gilrs:0"), &mut s, false) && o.admits(&ev("gilrs:1"), &mut s, false));
        o.give("gilrs:1");
        assert!(o.admits(&ev("gilrs:0"), &mut s, false) && !o.admits(&ev("gilrs:1"), &mut s, false));
        o.reset();
        assert!(o.admits(&ev("gilrs:1"), &mut s, false) && !o.exclusive());
        let mut c = PadOwners::copy("gilrs:1");
        c.give("gilrs:0");
        c.reset();
        assert!(c.exclusive() && c.admits(&ev("gilrs:1"), &mut s, false) && !c.admits(&ev("gilrs:0"), &mut s, false) && c.others().is_empty());
    }

    #[test]
    fn owners_match_a_pad_found_after_the_window_started() {
        let mut o = PadOwners::seat("evdev:/dev/input/by-id/pad-two");
        let mut s = crate::dev::InjectedPads::new();
        assert!(!o.admits(&ev("gilrs:0"), &mut s, false));
        o.pads_changed();
        s.plug("gilrs:0", "Pad two");
        s.set_node("gilrs:0", "evdev:/dev/input/by-id/pad-two");
        assert!(o.admits(&ev("gilrs:0"), &mut s, false), "the late pad is this window's: no dead pad");
    }

    #[test]
    fn owners_a_given_pad_taken_back_is_mine() {
        let mut o = PadOwners::seat("keyboard");
        o.give("gilrs:1");
        o.add_mine("gilrs:1");
        let mut s = program("gilrs:0", "gilrs:1");
        assert_eq!(o.owner(&ev("gilrs:1"), &mut s), Owner::Mine);
        assert!(o.others().is_empty());
    }

    #[test]
    fn more_players_than_monitors_warns() {
        assert_eq!(monitor_warning(2, 2), None);
        assert!(monitor_warning(4, 1).unwrap().contains("1 monitor:"));
    }
}
