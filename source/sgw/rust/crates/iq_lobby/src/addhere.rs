// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const LINK: &str = "Add another player on this PC";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddRequest {
    pub device: String,
    pub device_label: String,
    pub screen: i64,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddHere {
    pub open: bool,
    pub devices: Vec<(String, String)>,
    pub device_at: usize,
    pub screens: Vec<String>,
    pub screen_at: usize,
    pub name: String,
    pub note: String,
    pub added: Vec<String>,
    pub any_time: bool,
    pub limit: usize,
    pub here: usize,
    pub limit_note: String,
}

pub const NO_DEVICE: &str = "No keyboard or game pad for the other player: plug in a game pad or controller (the keyboard and mouse stay with this window).";

impl AddHere {
    pub fn new(devices: Vec<(String, String)>, screens: Vec<String>) -> AddHere {
        let screen_at = usize::from(screens.len() > 1);
        AddHere { devices, screens, screen_at, ..Default::default() }
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
        if self.open {
            self.note = if self.devices.is_empty() { NO_DEVICE.into() } else { String::new() };
        }
    }

    pub fn step(&mut self, which: i32, d: i32) {
        let (at, n) = if which == 0 { (&mut self.device_at, self.devices.len()) } else { (&mut self.screen_at, self.screens.len()) };
        if n > 0 {
            *at = ((*at as i64 + d.signum() as i64).rem_euclid(n as i64)) as usize;
        }
    }

    pub fn set_name(&mut self, text: &str) {
        self.name = text.trim().chars().take(12).collect();
    }

    pub fn set_devices(&mut self, devices: Vec<(String, String)>) {
        let keep = self.devices.get(self.device_at).map(|d| d.0.clone());
        self.devices = devices;
        self.device_at = keep.and_then(|k| self.devices.iter().position(|d| d.0 == k)).unwrap_or(0);
        if self.open && self.devices.is_empty() {
            self.note = NO_DEVICE.into();
        } else if self.note == NO_DEVICE {
            self.note.clear();
        }
    }

    pub fn device_text(&self) -> String {
        self.devices.get(self.device_at).map_or_else(|| "no gamepad or controller".to_string(), |d| d.1.clone())
    }

    pub fn screen_text(&self) -> String {
        self.screens.get(self.screen_at).cloned().unwrap_or_else(|| format!("Monitor {}", self.screen_at + 1))
    }

    pub fn full(&self) -> bool {
        self.limit > 0 && self.here.max(1) >= self.limit
    }

    pub fn confirm(&mut self) -> Option<AddRequest> {
        if self.full() {
            self.note = self.limit_note.clone();
            return None;
        }
        let Some((id, words)) = self.devices.get(self.device_at).cloned() else {
            self.note = NO_DEVICE.into();
            return None;
        };
        let name = if self.name.is_empty() { format!("Player {}", self.added.len() + 2) } else { self.name.clone() };
        let req = AddRequest { device: id.clone(), device_label: words.clone(), screen: self.screen_at as i64, name: name.clone() };
        self.devices.retain(|d| d.0 != id);
        self.device_at = 0;
        self.added.push(name.clone());
        self.here = self.here.max(1) + 1;
        self.name.clear();
        self.open = false;
        self.note = format!("{name} ({words}) joins from a window of their own on {}.", self.screen_text());
        Some(req)
    }

    pub fn failed(&mut self, why: &str) {
        self.added.pop();
        self.here = self.here.saturating_sub(1).max(1);
        self.note = why.to_string();
    }
}

pub fn unreachable(addr: &str, err: &str) -> String {
    use crate::addr::{addr_kind, AddrKind};
    let e = err.to_ascii_lowercase();
    let check = format!(" {NETCHECK_HINT} {addr}");
    if e.contains("failed to lookup") || e.contains("name or service not known") || e.contains("no address") || e.contains("not known") || e.contains("no such host") {
        return format!("Could not find a computer called {addr}: check the name. A Tailscale name works only while Tailscale is up on both PCs; on the local network type the host's address (it shows it in its waiting room).");
    }
    match addr_kind(addr) {
        AddrKind::LocalNetwork => format!("Could not reach {addr} on the local network: is the host game open and waiting? Are both PCs on the same network (a guest or visitors Wi-Fi often blocks PCs from reaching each other)? On Windows the first time the game may need to be allowed through the firewall (private networks).{check}"),
        AddrKind::Tailscale => format!("Could not reach {addr} over Tailscale: is the host game open and waiting? Is Tailscale up on both PCs?{check}"),
        AddrKind::ThisComputer => format!("Could not reach {addr} on this computer: is the host game open and waiting?"),
        AddrKind::Name => format!("Could not reach {addr}: is the host game open and waiting? A Tailscale name needs Tailscale up on both PCs; on the local network the host's address may work better.{check}"),
        AddrKind::Other => format!("Could not reach {addr}: is the host game open and waiting, and can this computer reach that address?{check}"),
    }
}

pub fn join_failed(addr: &str, err: &str) -> String {
    use crate::addr::{addr_kind, AddrKind};
    let e = err.to_ascii_lowercase();
    if e.contains("failed to lookup") || e.contains("name or service not known") || e.contains("no address") || e.contains("not known") || e.contains("no such host") {
        return unreachable(addr, err);
    }
    let lead = format!("Could not join {addr}: the host has not opened the lobby (or nothing is listening). Ask the host to press Open lobby.");
    let check = format!(" {NETCHECK_HINT} {addr}");
    match addr_kind(addr) {
        AddrKind::LocalNetwork => format!("{lead} Are both PCs on the same network (a guest or visitors Wi-Fi often blocks PCs from reaching each other)? On Windows the first time the game may need to be allowed through the firewall (private networks).{check}"),
        AddrKind::Tailscale => format!("{lead} Is Tailscale up on both PCs?{check}"),
        AddrKind::ThisComputer => lead,
        AddrKind::Name => format!("{lead} A Tailscale name needs Tailscale up on both PCs; on the local network the host's address may work better.{check}"),
        AddrKind::Other => format!("{lead} Can this computer reach that address?{check}"),
    }
}

pub const NETCHECK_HINT: &str = "To find which step fails, run: sgw netcheck";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapsed_then_add_a_pad_player_on_the_second_monitor() {
        let mut a = AddHere::new(vec![("pad1".into(), "Gamepad 1".into()), ("pad2".into(), "Gamepad 2".into())], vec!["Monitor 1".into(), "Monitor 2".into()]);
        assert!(!a.open, "collapsed");
        a.toggle();
        assert!(a.open && a.note.is_empty());
        assert_eq!((a.device_text(), a.screen_text()), ("Gamepad 1".into(), "Monitor 2".into()));
        a.step(0, 1);
        a.set_name("  Ed the second player ");
        let r = a.confirm().unwrap();
        assert_eq!(r, AddRequest { device: "pad2".into(), device_label: "Gamepad 2".into(), screen: 1, name: "Ed the secon".into() });
        assert!(!a.open && a.devices.len() == 1 && a.note.contains("Ed the secon"));
    }

    #[test]
    fn no_pad_says_plug_one_in() {
        let mut a = AddHere::new(vec![], vec!["Monitor 1".into()]);
        a.toggle();
        assert_eq!(a.note, NO_DEVICE);
        assert!(a.confirm().is_none());
        a.set_devices(vec![("p".into(), "Gamepad 1".into())]);
        assert!(a.note.is_empty());
        assert_eq!(a.confirm().unwrap().name, "Player 2");
    }

    #[test]
    fn unreachable_words() {
        assert!(unreachable("my-desk", "Connection refused (os error 111)").starts_with("Could not reach my-desk: is the host game open and waiting? A Tailscale name needs Tailscale up on both PCs"));
        let lan = unreachable("192.168.1.14", "timed out");
        assert!(lan.starts_with("Could not reach 192.168.1.14 on the local network: is the host game open and waiting?") && !lan.contains("Tailscale"), "{lan}");
        assert!(lan.contains("visitors Wi-Fi") && lan.contains("firewall (private networks)") && lan.ends_with("sgw netcheck 192.168.1.14"), "{lan}");
        let ts = unreachable("100.88.10.20:47070", "timed out");
        assert!(ts.starts_with("Could not reach 100.88.10.20:47070 over Tailscale:") && ts.contains("Is Tailscale up on both PCs?"), "{ts}");
        assert!(unreachable("my-desk.tail1234.ts.net", "refused").contains("over Tailscale"));
        assert_eq!(unreachable("127.0.0.3:5000", "refused"), "Could not reach 127.0.0.3:5000 on this computer: is the host game open and waiting?");
        let other = unreachable("8.8.8.8", "timed out");
        assert!(!other.contains("Tailscale") && !other.contains("local network"), "{other}");
        assert!(unreachable("my-desk", "failed to lookup address information: Name or service not known").starts_with("Could not find a computer called my-desk"));
    }

    #[test]
    fn join_failed_words() {
        let lan = join_failed("192.168.1.14:47830", "Connection refused (os error 111)");
        assert!(lan.starts_with("Could not join 192.168.1.14:47830: the host has not opened the lobby (or nothing is listening). Ask the host to press Open lobby."), "{lan}");
        assert!(lan.contains("firewall") && !lan.contains("Tailscale") && lan.ends_with("sgw netcheck 192.168.1.14:47830"), "{lan}");
        assert!(join_failed("100.88.10.20", "timed out").contains("Is Tailscale up on both PCs?"));
        assert_eq!(join_failed("127.0.0.1:5", "refused"), "Could not join 127.0.0.1:5: the host has not opened the lobby (or nothing is listening). Ask the host to press Open lobby.");
        assert!(join_failed("my-desk", "failed to lookup address information").starts_with("Could not find a computer called my-desk"));
    }
}
