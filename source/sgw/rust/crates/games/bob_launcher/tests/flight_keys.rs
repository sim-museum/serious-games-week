// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeSet;
use std::path::Path;

use bob_launcher::controls::{self, CMDS};
use bob_screens::help::{FLIGHT_KEYS, FLIGHT_PAD, FLIGHT_STICK};
use iq_pad::bind::{Half, Kind, Live, Src};
use iq_pad::evdev::{AbsAxis, Caps, Evdev, BTN_JOYSTICK};

fn dik(code: u32) -> Option<&'static str> {
    const T: &[(u32, &str)] = &[
        (0x02, "1"), (0x03, "2"), (0x04, "3"), (0x05, "4"), (0x06, "5"), (0x07, "6"), (0x08, "7"), (0x09, "8"), (0x0A, "9"), (0x0B, "0"),
        (0x10, "Q"), (0x11, "W"), (0x12, "E"), (0x13, "R"), (0x14, "T"), (0x15, "Y"), (0x16, "U"), (0x17, "I"), (0x18, "O"), (0x19, "P"),
        (0x1C, "Enter"), (0x1D, "Ctrl"), (0x1E, "A"), (0x1F, "S"), (0x20, "D"), (0x21, "F"), (0x22, "G"), (0x23, "H"), (0x24, "J"), (0x25, "K"),
        (0x26, "L"), (0x2A, "Shift"), (0x2C, "Z"), (0x2D, "X"), (0x2E, "C"), (0x2F, "V"), (0x30, "B"), (0x31, "N"), (0x32, "M"), (0x33, ","),
        (0x34, "."), (0x38, "Alt"), (0x39, "Space"), (0x3B, "F1"), (0x3C, "F2"), (0x3D, "F3"), (0x3E, "F4"), (0x3F, "F5"), (0x40, "F6"),
        (0x41, "F7"), (0x42, "F8"), (0x43, "F9"), (0x44, "F10"), (0x47, "Num7"), (0x48, "Num8"), (0x49, "Num9"), (0x4B, "Num4"), (0x4C, "Num5"),
        (0x4D, "Num6"), (0x4F, "Num1"), (0x50, "Num2"), (0x51, "Num3"), (0x52, "Num0"), (0x57, "F11"), (0x58, "F12"),
    ];
    T.iter().find(|(c, _)| *c == code).map(|(_, n)| *n)
}

#[test]
fn the_flight_keys_are_the_games_command_table() {
    let buttons: BTreeSet<&str> = CMDS.iter().filter(|c| matches!(c.kind, Kind::Button)).map(|c| c.id).collect();
    let keyed: BTreeSet<&str> = FLIGHT_KEYS.iter().map(|k| k.0).collect();
    assert_eq!(buttons, keyed);
    let src = std::env::var("BOB_SRC").map(std::path::PathBuf::from).unwrap_or_else(|_| Path::new(&std::env::var("HOME").unwrap_or_default()).join("bob"));
    let file = src.join("SRC/compat/bob_controls.cpp");
    let Ok(text) = std::fs::read_to_string(&file) else {
        eprintln!("the game's source is not here ({}): the keys are checked against CMDS only", file.display());
        return;
    };
    let body = &text[text.find("const CmdDef kCmds[]").expect("kCmds")..];
    let body = &body[..body.find("};").unwrap()];
    let mut seen = 0;
    for part in body.split("{\"").skip(1) {
        let id = &part[..part.find('"').unwrap()];
        if !part.contains("K_BUTTON") {
            continue;
        }
        let codes = &part[part.rfind('{').unwrap() + 1..part.find('}').unwrap()];
        let names: Vec<&str> = codes.split(',').map(|c| u32::from_str_radix(c.trim().trim_start_matches("0x"), 16).unwrap()).map(|c| dik(c).unwrap_or_else(|| panic!("{id}: scancode {c:#x}"))).collect();
        let (mods, keys): (Vec<&str>, Vec<&str>) = names.iter().partition(|n| matches!(**n, "Ctrl" | "Alt" | "Shift"));
        let want: BTreeSet<String> = keys.iter().map(|k| if mods.is_empty() { k.to_string() } else { format!("{}+{k}", mods.join("+")) }).collect();
        let (_, chords, _) = FLIGHT_KEYS.iter().find(|k| k.0 == id).unwrap_or_else(|| panic!("{id} is not in FLIGHT_KEYS"));
        let have: BTreeSet<String> = chords.iter().map(|c| c.to_string()).collect();
        assert_eq!(have, want, "{id}: the help's keys and the game's");
        seen += 1;
    }
    assert_eq!(seen, FLIGHT_KEYS.len(), "every key command of the game is checked");
}

fn live(kind: &str) -> Live {
    let ax = |code: u16, min: i32, max: i32, value: i32| AbsAxis { code, min, max, value };
    let caps = match kind {
        "pad" => Caps { name: "Pad".into(), abs: vec![ax(0, -32768, 32767, 0), ax(1, -32768, 32767, 0), ax(2, 0, 255, 0), ax(3, -32768, 32767, 0), ax(4, -32768, 32767, 0), ax(5, 0, 255, 0), ax(16, -1, 1, 0), ax(17, -1, 1, 0)],
                        keys: vec![0x130, 0x131, 0x133, 0x134, 0x136, 0x137, 0x13a, 0x13b, 0x13c, 0x13d, 0x13e], ff: true },
        _ => Caps { name: "Stick".into(), abs: vec![ax(0, 0, 1023, 512), ax(1, 0, 1023, 512), ax(5, 0, 255, 128), ax(6, 0, 255, 255), ax(16, -1, 1, 0), ax(17, -1, 1, 0)], keys: (0..12).map(|k| BTN_JOYSTICK + k).collect(), ff: false },
    };
    Live::new(format!("evdev:/by-id/{kind}"), Evdev::from_reader_any(Path::new("x"), caps, Box::new(std::io::empty())).unwrap())
}

#[test]
fn the_flight_pad_and_stick_are_the_launchers_defaults() {
    let p = live("pad");
    let b = controls::defaults(std::slice::from_ref(&p));
    let pad: BTreeSet<(String, String)> = b
        .map
        .iter()
        .map(|(id, src)| {
            let ctl = match *src {
                Src::Axis { code: 0 | 1, .. } => "LS",
                Src::Axis { code: 3 | 4, .. } => "RS",
                Src::Axis { code: 0x10, half: Half::Neg, .. } => "DpadLeft",
                Src::Axis { code: 0x10, .. } => "DpadRight",
                Src::Axis { code: 0x11, half: Half::Neg, .. } => "DpadUp",
                Src::Axis { code: 0x11, .. } => "DpadDown",
                Src::Button { code: 0x130, .. } => "A",
                Src::Button { code: 0x131, .. } => "B",
                Src::Button { code: 0x133, .. } => "X",
                Src::Button { code: 0x134, .. } => "Y",
                Src::Button { code: 0x136, .. } => "LB",
                Src::Button { code: 0x137, .. } => "RB",
                Src::Button { code: 0x13a, .. } => "Back",
                Src::Button { code: 0x13b, .. } => "Start",
                ref s => panic!("{id}: {s:?}"),
            };
            (id.clone(), ctl.to_string())
        })
        .collect();
    let want: BTreeSet<(String, String)> = FLIGHT_PAD.iter().map(|(c, k, _)| (c.to_string(), k.to_string())).collect();
    assert_eq!(pad, want, "the pad's defaults and the help's");
    let s = live("stick");
    let b = controls::defaults(std::slice::from_ref(&s));
    let axes: Vec<u16> = s.axes.iter().map(|a| a.code).filter(|c| !(0x10..=0x17).contains(c)).collect();
    let mut stick: BTreeSet<(String, String)> = BTreeSet::new();
    for (id, src) in &b.map {
        let ctl = match *src {
            Src::Axis { code: 0x10 | 0x11, .. } => "Hat".to_string(),
            Src::Axis { code, .. } => ["StickX", "StickY", "Rudder", "ThrottleLever"][axes.iter().position(|c| *c == code).unwrap()].to_string(),
            Src::Button { code, .. } => match s.buttons.iter().position(|c| *c == code).unwrap() {
                0 => "Trigger".to_string(),
                n => format!("Button{}", n + 1),
            },
        };
        stick.insert((id.clone(), ctl));
    }
    assert!(stick.remove(&("bombs".to_string(), "Button8".to_string())), "{stick:?}");
    let want: BTreeSet<(String, String)> = FLIGHT_STICK.iter().map(|(c, k, _)| (c.to_string(), k.to_string())).collect();
    assert_eq!(stick, want, "the stick's defaults and the help's");
}
