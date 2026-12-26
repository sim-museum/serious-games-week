// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_pad::dev::{PadSource, PadsOnly, SharedPads};
use iq_pad::kind::{DeviceDesc, DeviceKind};
use std::time::Instant;

fn extreme_3d() -> DeviceDesc {
    DeviceDesc { name: "Logitech Logitech Extreme 3D".into(), vendor: Some(0x046d), product: Some(0xc215), axes: vec![0, 1, 5, 6, 16, 17], buttons: (0x120..0x12c).collect(), sdl_mapping: false }
}

fn xbox360() -> DeviceDesc {
    DeviceDesc { name: "Microsoft X-Box 360 pad".into(), vendor: Some(0x045e), product: Some(0x028e), axes: vec![0, 1, 2, 3, 4, 5, 16, 17], buttons: vec![0x130, 0x131, 0x133, 0x134, 0x136, 0x137, 0x13a, 0x13b, 0x13c, 0x13d, 0x13e], sdl_mapping: true }
}

#[test]
fn a_flight_stick_is_not_listed_as_a_pad_and_its_presses_are_dropped() {
    let src = SharedPads::new();
    src.plug_desc("gilrs:0", xbox360());
    src.plug_desc("gilrs:1", extreme_3d());
    src.plug("gilrs:2", "Logitech G29 Driving Force Racing Wheel");
    src.plug("gilrs:3", "Sony Interactive Entertainment Wireless Controller");
    let mut p = PadsOnly::new(Box::new(src.clone()));
    let pads: Vec<String> = p.pads().into_iter().map(|x| x.path).collect();
    assert_eq!(pads, vec!["gilrs:0", "gilrs:3"]);
    let kinds: Vec<(String, DeviceKind)> = p.devices().into_iter().map(|(x, k)| (x.path, k)).collect();
    assert_eq!(kinds[1], ("gilrs:1".into(), DeviceKind::FlightStick));
    assert_eq!(kinds[1].1.label(), "flight stick (not a pad)");
    assert_eq!(kinds[2].1, DeviceKind::Wheel);
    src.press("gilrs:1", "a");
    src.press("gilrs:0", "a");
    src.press("gilrs:1", "rs");
    let ev: Vec<(String, String)> = p.poll(Instant::now()).into_iter().map(|e| (e.pad, e.name)).collect();
    assert_eq!(ev, vec![("gilrs:0".into(), "a".into())], "the stick's trigger and 12th button are not a pad's A and R3");
}

#[test]
fn the_seat_count_follows_the_pads_only() {
    let src = SharedPads::new();
    src.plug_desc("gilrs:1", extreme_3d());
    let mut p = PadsOnly::new(Box::new(src.clone()));
    assert!(p.pads().is_empty(), "a stick alone: no pads");
    src.plug_desc("gilrs:0", xbox360());
    assert_eq!(p.pads().len(), 1);
}
