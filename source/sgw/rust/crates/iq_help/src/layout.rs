// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Device {
    Keyboard,
    Mouse,
    Pad,
    Wheel,
    Stick,
}

impl Device {
    pub const ALL: [Device; 5] = [Device::Keyboard, Device::Mouse, Device::Pad, Device::Wheel, Device::Stick];

    pub fn of_kind(kind: iq_common::hints::InputKind) -> &'static [Device] {
        use iq_common::hints::InputKind as K;
        match kind {
            K::KeyboardMouse => &[Device::Keyboard, Device::Mouse],
            K::Pad => &[Device::Pad],
            K::Wheel => &[Device::Wheel, Device::Keyboard],
            K::Joystick => &[Device::Stick, Device::Keyboard],
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Device::Keyboard => "Keyboard",
            Device::Mouse => "Mouse",
            Device::Pad => "Gamepad",
            Device::Wheel => "Wheel and pedals",
            Device::Stick => "Flight stick",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub ids: Vec<&'static str>,
    pub label: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub r: f32,
}

impl Part {
    pub fn is_body(&self) -> bool {
        self.ids.is_empty()
    }

    pub fn centre(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub device: Device,
    pub parts: Vec<Part>,
    pub w: f32,
    pub h: f32,
    pub callouts: bool,
    pub label_x: (f32, f32),
}

impl Layout {
    pub fn of(device: Device) -> Layout {
        match device {
            Device::Keyboard => keyboard(),
            Device::Mouse => mouse(),
            Device::Pad => pad(),
            Device::Wheel => wheel(),
            Device::Stick => stick(),
        }
    }

    pub fn parts_of(&self, id: &str) -> Vec<usize> {
        self.parts.iter().enumerate().filter(|(_, p)| p.ids.iter().any(|i| *i == id)).map(|(k, _)| k).collect()
    }

    pub fn ids(&self) -> Vec<&'static str> {
        let mut v: Vec<&'static str> = self.parts.iter().flat_map(|p| p.ids.iter().copied()).collect();
        v.sort();
        v.dedup();
        v
    }
}

fn key(ids: &[&'static str], label: &'static str, x: f32, y: f32, w: f32, h: f32) -> Part {
    Part { ids: ids.to_vec(), label, x, y, w, h, r: 0.12 }
}

fn body(x: f32, y: f32, w: f32, h: f32, r: f32) -> Part {
    Part { ids: vec![], label: "", x, y, w, h, r }
}

fn round(ids: &[&'static str], label: &'static str, cx: f32, cy: f32, d: f32) -> Part {
    Part { ids: ids.to_vec(), label, x: cx - d / 2.0, y: cy - d / 2.0, w: d, h: d, r: d / 2.0 }
}

fn keyboard() -> Layout {
    let mut p = Vec::new();
    let row = |keys: &[(&'static str, &'static str, f32)], x0: f32, y: f32, p: &mut Vec<Part>| {
        let mut x = x0;
        for &(id, label, w) in keys {
            p.push(key(&[id], label, x, y, w, 1.0));
            x += w;
        }
    };
    p.push(key(&["Esc"], "Esc", 0.0, 0.0, 1.0, 1.0));
    for (k, (id, l)) in [("F1", "F1"), ("F2", "F2"), ("F3", "F3"), ("F4", "F4")].into_iter().enumerate() {
        p.push(key(&[id], l, 2.0 + k as f32, 0.0, 1.0, 1.0));
    }
    for (k, (id, l)) in [("F5", "F5"), ("F6", "F6"), ("F7", "F7"), ("F8", "F8")].into_iter().enumerate() {
        p.push(key(&[id], l, 6.5 + k as f32, 0.0, 1.0, 1.0));
    }
    for (k, (id, l)) in [("F9", "F9"), ("F10", "F10"), ("F11", "F11"), ("F12", "F12")].into_iter().enumerate() {
        p.push(key(&[id], l, 11.0 + k as f32, 0.0, 1.0, 1.0));
    }
    p.push(key(&["PrintScreen"], "Prt", 15.25, 0.0, 1.0, 1.0));
    p.push(key(&["ScrollLock"], "Scr", 16.25, 0.0, 1.0, 1.0));
    p.push(key(&["Pause"], "Pause", 17.25, 0.0, 1.0, 1.0));
    let y1 = 1.5;
    row(
        &[("`", "`", 1.0), ("1", "1", 1.0), ("2", "2", 1.0), ("3", "3", 1.0), ("4", "4", 1.0), ("5", "5", 1.0), ("6", "6", 1.0),
          ("7", "7", 1.0), ("8", "8", 1.0), ("9", "9", 1.0), ("0", "0", 1.0), ("-", "-", 1.0), ("=", "=", 1.0), ("Backspace", "Back", 2.0)],
        0.0, y1, &mut p,
    );
    row(
        &[("Tab", "Tab", 1.5), ("Q", "Q", 1.0), ("W", "W", 1.0), ("E", "E", 1.0), ("R", "R", 1.0), ("T", "T", 1.0), ("Y", "Y", 1.0),
          ("U", "U", 1.0), ("I", "I", 1.0), ("O", "O", 1.0), ("P", "P", 1.0), ("[", "[", 1.0), ("]", "]", 1.0), ("\\", "\\", 1.5)],
        0.0, y1 + 1.0, &mut p,
    );
    row(
        &[("Caps", "Caps", 1.75), ("A", "A", 1.0), ("S", "S", 1.0), ("D", "D", 1.0), ("F", "F", 1.0), ("G", "G", 1.0), ("H", "H", 1.0),
          ("J", "J", 1.0), ("K", "K", 1.0), ("L", "L", 1.0), (";", ";", 1.0), ("'", "'", 1.0), ("Enter", "Enter", 2.25)],
        0.0, y1 + 2.0, &mut p,
    );
    p.push(key(&["Shift", "LShift"], "Shift", 0.0, y1 + 3.0, 2.25, 1.0));
    row(
        &[("Z", "Z", 1.0), ("X", "X", 1.0), ("C", "C", 1.0), ("V", "V", 1.0), ("B", "B", 1.0), ("N", "N", 1.0), ("M", "M", 1.0),
          (",", ",", 1.0), (".", ".", 1.0), ("/", "/", 1.0)],
        2.25, y1 + 3.0, &mut p,
    );
    p.push(key(&["Shift", "RShift"], "Shift", 12.25, y1 + 3.0, 2.75, 1.0));
    let y5 = y1 + 4.0;
    p.push(key(&["Ctrl", "LCtrl"], "Ctrl", 0.0, y5, 1.25, 1.0));
    p.push(key(&["Super"], "Super", 1.25, y5, 1.25, 1.0));
    p.push(key(&["Alt", "LAlt"], "Alt", 2.5, y5, 1.25, 1.0));
    p.push(key(&["Space"], "Space", 3.75, y5, 6.25, 1.0));
    p.push(key(&["AltGr"], "AltGr", 10.0, y5, 1.25, 1.0));
    p.push(key(&["RSuper"], "Super", 11.25, y5, 1.25, 1.0));
    p.push(key(&["Menu"], "Menu", 12.5, y5, 1.25, 1.0));
    p.push(key(&["Ctrl", "RCtrl"], "Ctrl", 13.75, y5, 1.25, 1.0));
    for (k, (id, l)) in [("Insert", "Ins"), ("Home", "Home"), ("PageUp", "PgUp")].into_iter().enumerate() {
        p.push(key(&[id], l, 15.25 + k as f32, y1, 1.0, 1.0));
    }
    for (k, (id, l)) in [("Delete", "Del"), ("End", "End"), ("PageDown", "PgDn")].into_iter().enumerate() {
        p.push(key(&[id], l, 15.25 + k as f32, y1 + 1.0, 1.0, 1.0));
    }
    p.push(key(&["Up"], "\u{2191}", 16.25, y1 + 3.0, 1.0, 1.0));
    p.push(key(&["Left"], "\u{2190}", 15.25, y5, 1.0, 1.0));
    p.push(key(&["Down"], "\u{2193}", 16.25, y5, 1.0, 1.0));
    p.push(key(&["Right"], "\u{2192}", 17.25, y5, 1.0, 1.0));
    let nx = 18.5;
    for (k, (id, l)) in [("NumLock", "Num"), ("Num/", "/"), ("Num*", "*"), ("Num-", "-")].into_iter().enumerate() {
        p.push(key(&[id], l, nx + k as f32, y1, 1.0, 1.0));
    }
    for (r, ids) in [[("Num7", "7"), ("Num8", "8"), ("Num9", "9")], [("Num4", "4"), ("Num5", "5"), ("Num6", "6")], [("Num1", "1"), ("Num2", "2"), ("Num3", "3")]]
        .into_iter()
        .enumerate()
    {
        for (k, (id, l)) in ids.into_iter().enumerate() {
            p.push(key(&[id], l, nx + k as f32, y1 + 1.0 + r as f32, 1.0, 1.0));
        }
    }
    p.push(key(&["Num+"], "+", nx + 3.0, y1 + 1.0, 1.0, 2.0));
    p.push(key(&["NumEnter"], "Ent", nx + 3.0, y1 + 3.0, 1.0, 2.0));
    p.push(key(&["Num0"], "0", nx, y5, 2.0, 1.0));
    p.push(key(&["Num."], ".", nx + 2.0, y5, 1.0, 1.0));
    Layout { device: Device::Keyboard, parts: p, w: 22.5, h: 6.5, callouts: false, label_x: (0.0, 0.0) }
}

const COL: f32 = 9.0;

fn pad() -> Layout {
    let o = COL;
    let mut p = vec![
        body(o + 0.0, 1.4, 12.0, 4.4, 1.6),
        body(o + 0.2, 3.6, 3.6, 3.8, 1.8),
        body(o + 8.2, 3.6, 3.6, 3.8, 1.8),
    ];
    p.push(Part { ids: vec!["LT"], label: "LT", x: o + 1.0, y: 0.0, w: 2.2, h: 0.6, r: 0.25 });
    p.push(Part { ids: vec!["RT"], label: "RT", x: o + 8.8, y: 0.0, w: 2.2, h: 0.6, r: 0.25 });
    p.push(Part { ids: vec!["LB"], label: "LB", x: o + 0.8, y: 0.75, w: 2.8, h: 0.55, r: 0.25 });
    p.push(Part { ids: vec!["RB"], label: "RB", x: o + 8.4, y: 0.75, w: 2.8, h: 0.55, r: 0.25 });
    p.push(round(&["LS", "L3"], "L", o + 2.6, 3.0, 1.6));
    p.push(round(&["RS", "R3"], "R", o + 7.7, 4.7, 1.6));
    let (dx, dy, s) = (o + 4.3, 4.7, 0.7);
    p.push(Part { ids: vec!["DpadUp", "Dpad"], label: "\u{25b2}", x: dx - s / 2.0, y: dy - s * 1.5, w: s, h: s, r: 0.1 });
    p.push(Part { ids: vec!["DpadDown", "Dpad"], label: "\u{25bc}", x: dx - s / 2.0, y: dy + s / 2.0, w: s, h: s, r: 0.1 });
    p.push(Part { ids: vec!["DpadLeft", "Dpad"], label: "\u{25c0}", x: dx - s * 1.5, y: dy - s / 2.0, w: s, h: s, r: 0.1 });
    p.push(Part { ids: vec!["DpadRight", "Dpad"], label: "\u{25b6}", x: dx + s / 2.0, y: dy - s / 2.0, w: s, h: s, r: 0.1 });
    p.push(Part { ids: vec!["Back"], label: "Back", x: o + 4.6, y: 2.6, w: 1.0, h: 0.5, r: 0.25 });
    p.push(Part { ids: vec!["Start"], label: "Start", x: o + 6.4, y: 2.6, w: 1.0, h: 0.5, r: 0.25 });
    let (fx, fy) = (o + 9.4, 3.0);
    p.push(round(&["Y"], "Y", fx, fy - 0.75, 0.8));
    p.push(round(&["A"], "A", fx, fy + 0.75, 0.8));
    p.push(round(&["X"], "X", fx - 0.75, fy, 0.8));
    p.push(round(&["B"], "B", fx + 0.75, fy, 0.8));
    Layout { device: Device::Pad, parts: p, w: 12.0 + 2.0 * COL, h: 7.6, callouts: true, label_x: (o - 0.4, o + 12.4) }
}

fn mouse() -> Layout {
    let o = COL;
    let p = vec![
        body(o, 0.0, 4.0, 6.6, 2.0),
        Part { ids: vec!["Left", "Click", "DoubleClick", "Drag"], label: "L", x: o + 0.15, y: 0.15, w: 1.8, h: 2.5, r: 0.5 },
        Part { ids: vec!["Right"], label: "R", x: o + 2.05, y: 0.15, w: 1.8, h: 2.5, r: 0.5 },
        Part { ids: vec!["Wheel", "Middle"], label: "", x: o + 1.7, y: 0.7, w: 0.6, h: 1.3, r: 0.3 },
        Part { ids: vec!["Move", "Hover"], label: "move", x: o + 1.0, y: 3.4, w: 2.0, h: 2.0, r: 1.0 },
    ];
    Layout { device: Device::Mouse, parts: p, w: 4.0 + 2.0 * COL, h: 6.6, callouts: true, label_x: (o - 0.4, o + 4.4) }
}

fn wheel() -> Layout {
    let o = COL;
    let p = vec![
        Part { ids: vec!["Steer"], label: "", x: o, y: 0.0, w: 8.0, h: 8.0, r: 4.0 },
        body(o + 1.0, 1.0, 6.0, 6.0, 3.0),
        body(o + 2.6, 2.6, 2.8, 2.8, 0.6),
        Part { ids: vec!["PaddleLeft", "ShiftDown"], label: "-", x: o - 0.7, y: 2.6, w: 0.6, h: 1.8, r: 0.25 },
        Part { ids: vec!["PaddleRight", "ShiftUp"], label: "+", x: o + 8.1, y: 2.6, w: 0.6, h: 1.8, r: 0.25 },
        round(&["Button1"], "1", o + 3.2, 3.2, 0.7),
        round(&["Button2"], "2", o + 4.8, 3.2, 0.7),
        round(&["Button3"], "3", o + 3.2, 4.8, 0.7),
        round(&["Button4"], "4", o + 4.8, 4.8, 0.7),
        Part { ids: vec!["Clutch"], label: "C", x: o + 1.2, y: 8.8, w: 1.4, h: 2.4, r: 0.3 },
        Part { ids: vec!["Brake"], label: "B", x: o + 3.3, y: 8.8, w: 1.4, h: 2.4, r: 0.3 },
        Part { ids: vec!["Throttle"], label: "T", x: o + 5.4, y: 8.4, w: 1.4, h: 2.8, r: 0.3 },
    ];
    Layout { device: Device::Wheel, parts: p, w: 8.0 + 2.0 * COL, h: 11.4, callouts: true, label_x: (o - 0.9, o + 8.9) }
}

fn stick() -> Layout {
    let o = COL;
    let p = vec![
        body(o + 0.5, 8.0, 5.0, 1.6, 0.6),
        Part { ids: vec!["StickX", "StickY", "Stick"], label: "", x: o + 2.2, y: 2.0, w: 1.6, h: 6.2, r: 0.7 },
        round(&["Hat"], "hat", o + 3.0, 1.2, 1.0),
        Part { ids: vec!["Trigger", "Button1"], label: "1", x: o + 1.6, y: 3.0, w: 0.6, h: 1.0, r: 0.25 },
        round(&["Button2"], "2", o + 3.9, 2.0, 0.6),
        round(&["Button3"], "3", o + 4.2, 3.0, 0.6),
        round(&["Button4"], "4", o + 2.0, 2.0, 0.6),
        Part { ids: vec!["ThrottleLever", "Throttle"], label: "thr", x: o + 6.2, y: 4.0, w: 1.2, h: 4.6, r: 0.4 },
        Part { ids: vec!["Rudder"], label: "rudder", x: o + 0.5, y: 10.2, w: 5.0, h: 1.2, r: 0.4 },
    ];
    Layout { device: Device::Stick, parts: p, w: 7.6 + 2.0 * COL, h: 11.6, callouts: true, label_x: (o - 0.4, o + 7.8) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_device_fits_its_box_and_keys_do_not_overlap() {
        for d in Device::ALL {
            let l = Layout::of(d);
            for p in &l.parts {
                assert!(p.x >= -0.01 && p.y >= -0.01 && p.x + p.w <= l.w + 0.01 && p.y + p.h <= l.h + 0.01, "{d:?} {p:?}");
            }
        }
        let k = Layout::of(Device::Keyboard);
        for (i, a) in k.parts.iter().enumerate() {
            for b in &k.parts[i + 1..] {
                let o = a.x < b.x + b.w - 0.01 && b.x < a.x + a.w - 0.01 && a.y < b.y + b.h - 0.01 && b.y < a.y + a.h - 0.01;
                assert!(!o, "{a:?} overlaps {b:?}");
            }
        }
        assert_eq!(k.parts_of("Ctrl").len(), 2);
        assert_eq!(Layout::of(Device::Pad).parts_of("Dpad").len(), 4);
    }
}
