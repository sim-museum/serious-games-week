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

#[cfg(test)]
mod tests {
    use super::*;
    use DeviceKind::*;

    fn devs(v: &[(&str, DeviceKind)]) -> Vec<(String, DeviceKind)> {
        v.iter().map(|(a, k)| (a.to_string(), *k)).collect()
    }

    #[test]
    fn keyboard_unless_the_games_controller_is_there() {
        let none = devs(&[]);
        let pad = devs(&[("pad1", Gamepad)]);
        let stick = devs(&[("stick", FlightStick)]);
        let wheel = devs(&[("wheel", Wheel)]);
        let both = devs(&[("stick", FlightStick), ("wheel", Wheel)]);
        for g in ["pokeriq", "go", "kramnikchess", "bridgeiq", "MON", "THU"] {
            for d in [&none, &pad, &stick, &wheel, &both] {
                assert_eq!(default_controller(preferred_kinds(g), d, &[]), None, "{g}: keyboard and mouse");
            }
        }
        let tue = preferred_kinds("ultimate");
        assert_eq!(default_controller(tue, &none, &[]), None);
        assert_eq!(default_controller(tue, &pad, &[]).as_deref(), Some("pad1"));
        assert_eq!(default_controller(tue, &stick, &[]), None, "Ultimate: a joystick is not its controller");
        for g in ["racer", "SAT"] {
            let p = preferred_kinds(g);
            assert_eq!(default_controller(p, &none, &[]), None, "{g}");
            assert_eq!(default_controller(p, &pad, &[]), None, "{g}: a pad is not its first choice");
            assert_eq!(default_controller(p, &stick, &[]).as_deref(), Some("stick"), "{g}");
            assert_eq!(default_controller(p, &wheel, &[]).as_deref(), Some("wheel"), "{g}");
            assert_eq!(default_controller(p, &both, &[]).as_deref(), Some("wheel"), "{g}: a wheel wins over a joystick");
        }
        for g in ["bob", "SUN"] {
            let p = preferred_kinds(g);
            assert_eq!(default_controller(p, &none, &[]), None, "{g}");
            assert_eq!(default_controller(p, &pad, &[]), None, "{g}");
            assert_eq!(default_controller(p, &wheel, &[]), None, "{g}: no wheel for the flight sim");
            assert_eq!(default_controller(p, &stick, &[]).as_deref(), Some("stick"), "{g}");
            assert_eq!(default_controller(p, &both, &[]).as_deref(), Some("stick"), "{g}");
        }
    }

    #[test]
    fn the_next_player_gets_the_next_free_one() {
        let two = devs(&[("pad1", Gamepad), ("pad2", Gamepad)]);
        let tue = preferred_kinds("TUE");
        assert_eq!(default_controller(tue, &two, &[]).as_deref(), Some("pad1"));
        assert_eq!(default_controller(tue, &two, &["pad1".into()]).as_deref(), Some("pad2"));
        assert_eq!(default_controller(tue, &two, &["pad1".into(), "pad2".into()]), None, "then keyboard and mouse");
        let both = devs(&[("wheel", Wheel), ("stick", FlightStick)]);
        assert_eq!(default_controller(preferred_kinds("SAT"), &both, &["wheel".into()]).as_deref(), Some("stick"));
        assert_eq!(default_controller(preferred_kinds("SUN"), &both, &["stick".into()]), None, "then keyboard and mouse");
    }
}
