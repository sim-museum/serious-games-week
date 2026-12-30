// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::kind::DeviceKind;

pub fn preferred_kinds(game: &str) -> &'static [DeviceKind] {
    match game {
        "ultimate" | "TUE" => &[DeviceKind::Gamepad],
        "racer" | "SAT" => &[DeviceKind::Wheel, DeviceKind::FlightStick],
        "bob" | "SUN" => &[DeviceKind::FlightStick],
        _ => &[],
    }
}

pub fn default_controller(prefer: &[DeviceKind], devices: &[(String, DeviceKind)], taken: &[String]) -> Option<String> {
    prefer.iter().find_map(|k| devices.iter().find(|(id, kind)| kind == k && !taken.contains(id)).map(|(id, _)| id.clone()))
}

