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

