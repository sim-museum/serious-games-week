// SPDX-License-Identifier: MPL-2.0

use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub const PRESS: f64 = 0.6;
pub const RELEASE: f64 = 0.4;
pub const SLOTS: usize = 3;

pub mod jb {
    pub const A: i64 = 0;
    pub const B: i64 = 1;
    pub const X: i64 = 2;
    pub const Y: i64 = 3;
    pub const BACK: i64 = 4;
    pub const GUIDE: i64 = 5;
    pub const START: i64 = 6;
    pub const LEFT_STICK: i64 = 7;
    pub const RIGHT_STICK: i64 = 8;
    pub const LEFT_SHOULDER: i64 = 9;
    pub const RIGHT_SHOULDER: i64 = 10;
    pub const DPAD_UP: i64 = 11;
    pub const DPAD_DOWN: i64 = 12;
    pub const DPAD_LEFT: i64 = 13;
    pub const DPAD_RIGHT: i64 = 14;
}
pub mod ja {
    pub const LEFT_X: i64 = 0;
    pub const LEFT_Y: i64 = 1;
    pub const RIGHT_X: i64 = 2;
    pub const RIGHT_Y: i64 = 3;
    pub const TRIGGER_LEFT: i64 = 4;
    pub const TRIGGER_RIGHT: i64 = 5;
}

#[derive(Clone, Debug)]
pub struct RawPad {
    pub buttons: [bool; 24],
    pub axes: [f32; 10],
}
impl Default for RawPad {
    fn default() -> Self {
        RawPad { buttons: [false; 24], axes: [0.0; 10] }
    }
}
impl RawPad {
    pub fn button(&self, i: i64) -> bool {
        usize::try_from(i).ok().and_then(|i| self.buttons.get(i)).copied().unwrap_or(false)
    }
    pub fn axis(&self, i: i64) -> f64 {
        usize::try_from(i).ok().and_then(|i| self.axes.get(i)).copied().unwrap_or(0.0) as f64
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PadEvent {
    Button { device: i64, index: i64, pressed: bool },
    Motion { device: i64, axis: i64, value: f64 },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Button,
    Trigger,
    Stick,
}

pub struct Control {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    pub logical: [i64; 2],
}

use jb::*;
pub const CONTROLS: [Control; 19] = [
    Control { id: "a", label: "A (bottom face button)", kind: Kind::Button, logical: [A, 0] },
    Control { id: "b", label: "B (right face button)", kind: Kind::Button, logical: [B, 0] },
    Control { id: "x", label: "X (left face button)", kind: Kind::Button, logical: [X, 0] },
    Control { id: "y", label: "Y (top face button)", kind: Kind::Button, logical: [Y, 0] },
    Control { id: "lb", label: "LB (left bumper)", kind: Kind::Button, logical: [LEFT_SHOULDER, 0] },
    Control { id: "rb", label: "RB (right bumper)", kind: Kind::Button, logical: [RIGHT_SHOULDER, 0] },
    Control { id: "lt", label: "LT (left trigger)", kind: Kind::Trigger, logical: [ja::TRIGGER_LEFT, 0] },
    Control { id: "rt", label: "RT (right trigger)", kind: Kind::Trigger, logical: [ja::TRIGGER_RIGHT, 0] },
    Control { id: "up", label: "D-pad up", kind: Kind::Button, logical: [DPAD_UP, 0] },
    Control { id: "down", label: "D-pad down", kind: Kind::Button, logical: [DPAD_DOWN, 0] },
    Control { id: "left", label: "D-pad left", kind: Kind::Button, logical: [DPAD_LEFT, 0] },
    Control { id: "right", label: "D-pad right", kind: Kind::Button, logical: [DPAD_RIGHT, 0] },
    Control { id: "back", label: "Back / View", kind: Kind::Button, logical: [BACK, 0] },
    Control { id: "start", label: "Start / Menu", kind: Kind::Button, logical: [START, 0] },
    Control { id: "guide", label: "Guide", kind: Kind::Button, logical: [GUIDE, 0] },
    Control { id: "l3", label: "L3 (left stick click)", kind: Kind::Button, logical: [LEFT_STICK, 0] },
    Control { id: "r3", label: "R3 (right stick click)", kind: Kind::Button, logical: [RIGHT_STICK, 0] },
    Control { id: "ls", label: "Left stick", kind: Kind::Stick, logical: [ja::LEFT_X, ja::LEFT_Y] },
    Control { id: "rs", label: "Right stick", kind: Kind::Stick, logical: [ja::RIGHT_X, ja::RIGHT_Y] },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bind {
    Button(i64),
    Axis { axis: i64, sign: i64 },
    Stick { x: i64, sx: i64, y: i64, sy: i64 },
    None,
}

#[derive(Clone, Debug)]
pub struct Bindings {
    pub map: BTreeMap<&'static str, Bind>,
    pub capturing: String,
    pub capture_step: i64,
    pub capture_note: String,
    held: BTreeMap<&'static str, bool>,
    rest: BTreeMap<i64, f64>,
    span: BTreeMap<i64, (f64, f64)>,
}

impl Default for Bindings {
    fn default() -> Self {
        Bindings::new()
    }
}

pub fn control(id: &str) -> Option<&'static Control> {
    CONTROLS.iter().find(|c| c.id == id)
}

impl Bindings {
    pub fn new() -> Bindings {
        let mut b = Bindings {
            map: BTreeMap::new(),
            capturing: String::new(),
            capture_step: 0,
            capture_note: String::new(),
            held: BTreeMap::new(),
            rest: BTreeMap::new(),
            span: BTreeMap::new(),
        };
        b.defaults();
        b
    }

    pub fn defaults(&mut self) {
        self.map.clear();
        for c in CONTROLS.iter() {
            self.map.insert(
                c.id,
                match c.kind {
                    Kind::Button => Bind::Button(c.logical[0]),
                    Kind::Trigger => Bind::Axis { axis: c.logical[0], sign: 1 },
                    Kind::Stick => Bind::Stick { x: c.logical[0], sx: 1, y: c.logical[1], sy: 1 },
                },
            );
        }
    }

    fn get(&self, id: &str) -> Bind {
        self.map.get(id).copied().unwrap_or(Bind::None)
    }

    pub fn swap(&mut self, a: &'static str, b: &'static str) {
        let (ba, bb) = (self.get(a), self.get(b));
        self.map.insert(a, bb);
        self.map.insert(b, ba);
    }

    pub fn swapped(&self, a: &str, b: &str) -> bool {
        let (ca, cb) = (control(a).unwrap(), control(b).unwrap());
        self.get(a) == Bind::Button(cb.logical[0]) && self.get(b) == Bind::Button(ca.logical[0])
    }

    pub fn standard(&self, a: &str, b: &str) -> bool {
        let (ca, cb) = (control(a).unwrap(), control(b).unwrap());
        self.get(a) == Bind::Button(ca.logical[0]) && self.get(b) == Bind::Button(cb.logical[0])
    }

    pub fn faces_turned(&self) -> bool {
        let faces = ["a", "b", "x", "y"];
        if !faces.iter().all(|f| matches!(self.get(f), Bind::Button(n) if (jb::A..=jb::Y).contains(&n))) {
            return false;
        }
        let pair = |p: &str, q: &str| self.standard(p, q) || self.swapped(p, q);
        !(pair("a", "b") && pair("x", "y"))
    }

    pub fn face_letter(&self, id: &str) -> &'static str {
        let own = match id {
            "a" => "A",
            "b" => "B",
            "x" => "X",
            "y" => "Y",
            _ => "?",
        };
        if !vu_sim::fixes::hints_name_bound_buttons() || !self.faces_turned() {
            return own;
        }
        match self.get(id) {
            Bind::Button(n) => ["A", "B", "X", "Y"].get(n as usize).copied().unwrap_or(own),
            _ => own,
        }
    }

    pub fn describe(&self, id: &str) -> String {
        let sg = |s: i64| if s > 0 { "+" } else { "-" };
        match self.get(id) {
            Bind::None => "unbound".into(),
            Bind::Button(n) => format!("button {n}"),
            Bind::Stick { x, sx, y, sy } => format!("axes {x} {} / {y} {}", sg(sx), sg(sy)),
            Bind::Axis { axis, sign } => format!("axis {axis} {}", sg(sign)),
        }
    }

    fn down(raw: &RawPad, b: Bind) -> bool {
        match b {
            Bind::Button(n) => raw.button(n),
            Bind::Axis { axis, sign } => raw.axis(axis) * sign as f64 >= PRESS,
            _ => false,
        }
    }

    pub fn pressed(&self, raw: &RawPad, button: i64) -> bool {
        for c in CONTROLS.iter() {
            if c.kind == Kind::Button && c.logical[0] == button {
                return Self::down(raw, self.get(c.id));
            }
        }
        false
    }

    pub fn axis(&self, raw: &RawPad, a: i64) -> f64 {
        for c in CONTROLS.iter() {
            let b = self.get(c.id);
            if c.kind == Kind::Trigger && c.logical[0] == a {
                return match b {
                    Bind::Button(n) => {
                        if raw.button(n) { 1.0 } else { 0.0 }
                    }
                    Bind::Axis { axis, sign } => (raw.axis(axis) * sign as f64).clamp(0.0, 1.0),
                    _ => 0.0,
                };
            }
            if c.kind == Kind::Stick && c.logical.contains(&a) {
                if let Bind::Stick { x, sx, y, sy } = b {
                    let is_x = a == c.logical[0];
                    return if is_x { raw.axis(x) * sx as f64 } else { raw.axis(y) * sy as f64 };
                }
            }
        }
        0.0
    }

    pub fn stick(&self, raw: &RawPad, id: &str) -> (f64, f64) {
        let c = control(id).unwrap();
        (self.axis(raw, c.logical[0]), self.axis(raw, c.logical[1]))
    }

    pub fn translate(&mut self, ev: PadEvent) -> Option<PadEvent> {
        match ev {
            PadEvent::Button { device, index, pressed } => {
                for c in CONTROLS.iter() {
                    if c.kind == Kind::Button && self.get(c.id) == Bind::Button(index) {
                        return Some(PadEvent::Button { device, index: c.logical[0], pressed });
                    }
                }
                None
            }
            PadEvent::Motion { device, axis, value } => {
                for c in CONTROLS.iter() {
                    let Bind::Axis { axis: ba, sign } = self.get(c.id) else { continue };
                    if c.kind != Kind::Button || ba != axis {
                        continue;
                    }
                    let v = value * sign as f64;
                    let was = self.held.get(c.id).copied().unwrap_or(false);
                    if (!was && v >= PRESS) || (was && v < RELEASE) {
                        self.held.insert(c.id, !was);
                        return Some(PadEvent::Button { device, index: c.logical[0], pressed: !was });
                    }
                }
                None
            }
        }
    }

    pub fn begin_capture(&mut self, id: &str, raw: Option<&RawPad>) {
        self.capturing = id.to_string();
        self.capture_step = 0;
        self.rest.clear();
        self.span.clear();
        if let Some(r) = raw {
            for a in 0..10 {
                self.rest.insert(a, r.axis(a));
            }
        }
        let c = control(id).unwrap();
        self.capture_note = if c.kind == Kind::Stick {
            format!("{}: push it RIGHT", c.label)
        } else {
            format!("{}: press it now", c.label)
        };
    }

    pub fn cancel_capture(&mut self) {
        self.capturing.clear();
        self.capture_note.clear();
    }

    pub fn capture(&mut self, ev: PadEvent) -> bool {
        if self.capturing.is_empty() {
            return false;
        }
        let c = control(&self.capturing).unwrap();
        let got: Bind = match ev {
            PadEvent::Button { index, pressed: true, .. } if c.kind != Kind::Stick => Bind::Button(index),
            PadEvent::Motion { axis, value, .. } => {
                let r = self.rest.get(&axis).copied().unwrap_or(0.0);
                let (lo, hi) = self.span.get(&axis).copied().unwrap_or((r, r));
                self.span.insert(axis, (lo.min(value), hi.max(value)));
                let sign = if value >= PRESS && value - lo >= PRESS {
                    1
                } else if value <= -PRESS && hi - value >= PRESS && c.kind != Kind::Trigger {
                    -1
                } else {
                    return false;
                };
                Bind::Axis { axis, sign }
            }
            _ => return false,
        };
        if c.kind == Kind::Stick {
            let Bind::Axis { axis, sign } = got else { return false };
            let cur = self.get(c.id);
            let (mut x, mut sx, mut y, mut sy) = match cur {
                Bind::Stick { x, sx, y, sy } => (x, sx, y, sy),
                _ => (-1, 1, -1, 1),
            };
            if self.capture_step == 0 {
                x = axis;
                sx = sign;
                self.map.insert(c.id, Bind::Stick { x, sx, y, sy });
                self.capture_step = 1;
                self.capture_note = format!("{}: now push it DOWN", c.label);
                return true;
            }
            if axis == x {
                return false;
            }
            y = axis;
            sy = sign;
            self.map.insert(c.id, Bind::Stick { x, sx, y, sy });
        } else {
            self.bind_swapping(c.id, got);
        }
        self.capturing.clear();
        self.capture_note.clear();
        true
    }

    fn bind_swapping(&mut self, id: &'static str, got: Bind) {
        let old = self.get(id);
        let keys: Vec<&'static str> = self.map.keys().copied().collect();
        for k in keys {
            if k != id && Self::same(self.get(k), got) {
                self.map.insert(k, old);
            }
        }
        self.map.insert(id, got);
    }

    fn same(a: Bind, b: Bind) -> bool {
        match (a, b) {
            (Bind::Button(x), Bind::Button(y)) => x == y,
            (Bind::Axis { axis: a1, sign: s1 }, Bind::Axis { axis: a2, sign: s2 }) => a1 == a2 && s1 == s2,
            _ => false,
        }
    }

    pub fn slot_path(slot: usize, dir: &std::path::Path) -> std::path::PathBuf {
        dir.join(format!("bindings_{slot}.json"))
    }

    pub fn to_json(&self) -> String {
        let mut top = Map::new();
        for (id, b) in &self.map {
            let mut m = Map::new();
            match *b {
                Bind::Button(n) => {
                    m.insert("button".into(), n.into());
                }
                Bind::Axis { axis, sign } => {
                    m.insert("axis".into(), axis.into());
                    m.insert("sign".into(), sign.into());
                }
                Bind::Stick { x, sx, y, sy } => {
                    m.insert("x".into(), x.into());
                    m.insert("sx".into(), sx.into());
                    m.insert("y".into(), y.into());
                    m.insert("sy".into(), sy.into());
                }
                Bind::None => {}
            }
            top.insert((*id).to_string(), Value::Object(m));
        }
        serde_json::to_string_pretty(&Value::Object(top)).unwrap()
    }

    pub fn from_json(&mut self, text: &str) -> bool {
        let Ok(Value::Object(d)) = serde_json::from_str::<Value>(text) else { return false };
        let mut m: BTreeMap<&'static str, Bind> = BTreeMap::new();
        for c in CONTROLS.iter() {
            let Some(Value::Object(b)) = d.get(c.id) else { continue };
            let n = |k: &str| b.get(k).and_then(|v| v.as_f64()).map(|f| f as i64);
            let bind = if let Some(x) = n("button") {
                Bind::Button(x)
            } else if let (Some(x), Some(sx), Some(y), Some(sy)) = (n("x"), n("sx"), n("y"), n("sy")) {
                Bind::Stick { x, sx, y, sy }
            } else if let (Some(axis), Some(sign)) = (n("axis"), n("sign")) {
                Bind::Axis { axis, sign }
            } else {
                Bind::None
            };
            m.insert(c.id, bind);
        }
        if m.is_empty() {
            return false;
        }
        self.defaults();
        for (k, v) in m {
            self.map.insert(k, v);
        }
        self.repair();
        true
    }

    pub fn repair(&mut self) {
        let used = |b: &Self, skip: &str, axis: i64| {
            b.map.iter().any(|(k, v)| {
                *k != skip
                    && match *v {
                        Bind::Axis { axis: a, .. } => a == axis,
                        Bind::Stick { x, y, .. } => x == axis || y == axis,
                        _ => false,
                    }
            })
        };
        for id in ["lt", "rt"] {
            let c = control(id).unwrap();
            if let Bind::Axis { axis, sign: -1 } = self.get(id) {
                if [ja::TRIGGER_LEFT, ja::TRIGGER_RIGHT].contains(&axis) && !used(self, id, c.logical[0]) {
                    self.map.insert(c.id, Bind::Axis { axis: c.logical[0], sign: 1 });
                }
            }
        }
        if let (Bind::Stick { x: lx, y: ly, .. }, Bind::Stick { x, y, .. }) = (self.get("ls"), self.get("rs")) {
            let c = control("rs").unwrap();
            if [x, y].iter().any(|a| *a == lx || *a == ly) && !c.logical.iter().any(|a| used(self, "rs", *a)) {
                self.map.insert(c.id, Bind::Stick { x: c.logical[0], sx: 1, y: c.logical[1], sy: 1 });
            }
        }
    }

    pub fn save_slot(&self, slot: usize, dir: &std::path::Path) -> bool {
        std::fs::create_dir_all(dir).is_ok() && std::fs::write(Self::slot_path(slot, dir), self.to_json()).is_ok()
    }

    pub fn load_slot(&mut self, slot: usize, dir: &std::path::Path) -> bool {
        std::fs::read_to_string(Self::slot_path(slot, dir)).map(|t| self.from_json(&t)).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_let_go_binds_nothing_and_let_go_bindings_are_repaired_on_load() {
        let mut b = Bindings::new();
        let mut raw = RawPad::default();
        raw.axes[ja::TRIGGER_LEFT as usize] = 1.0;
        b.begin_capture("rt", Some(&raw));
        assert!(!b.capture(PadEvent::Motion { device: 0, axis: ja::TRIGGER_LEFT, value: 0.0 }), "LT let go: not RT");
        assert!(b.capture(PadEvent::Motion { device: 0, axis: ja::TRIGGER_RIGHT, value: 1.0 }));
        assert_eq!(b.get("rt"), Bind::Axis { axis: ja::TRIGGER_RIGHT, sign: 1 });
        for rest in [0.0, -1.0] {
            let mut b = Bindings::new();
            b.map.insert("rt", Bind::None);
            let mut raw = RawPad::default();
            raw.axes[ja::TRIGGER_RIGHT as usize] = 1.0;
            raw.axes[ja::TRIGGER_LEFT as usize] = rest as f32;
            b.begin_capture("rt", Some(&raw));
            assert!(!b.capture(PadEvent::Motion { device: 0, axis: ja::TRIGGER_RIGHT, value: 0.98 }), "held: not yet");
            assert!(!b.capture(PadEvent::Motion { device: 0, axis: ja::TRIGGER_RIGHT, value: rest }), "let go: nothing");
            assert!(b.capture(PadEvent::Motion { device: 0, axis: ja::TRIGGER_RIGHT, value: 1.0 }), "pulled again: RT (rest {rest})");
            assert_eq!(b.get("rt"), Bind::Axis { axis: ja::TRIGGER_RIGHT, sign: 1 });
        }
        let mut raw = RawPad::default();
        raw.axes[ja::LEFT_Y as usize] = 1.0;
        b.begin_capture("rs", Some(&raw));
        assert!(!b.capture(PadEvent::Motion { device: 0, axis: ja::LEFT_Y, value: 0.0 }), "the left stick let go: not the right stick");
        assert!(b.capture(PadEvent::Motion { device: 0, axis: ja::RIGHT_X, value: 0.9 }));
        assert!(b.capture(PadEvent::Motion { device: 0, axis: ja::RIGHT_Y, value: 0.9 }));
        assert_eq!(b.get("rs"), Bind::Stick { x: ja::RIGHT_X, sx: 1, y: ja::RIGHT_Y, sy: 1 });
        let broken = r#"{"lt":{"axis":4,"sign":1},"rt":{"axis":4,"sign":-1},"ls":{"x":0,"sx":1,"y":1,"sy":1},"rs":{"x":1,"sx":-1,"y":3,"sy":1}}"#;
        let mut b = Bindings::new();
        assert!(b.from_json(broken));
        assert_eq!(b.get("rt"), Bind::Axis { axis: ja::TRIGGER_RIGHT, sign: 1 });
        assert_eq!(b.get("lt"), Bind::Axis { axis: ja::TRIGGER_LEFT, sign: 1 });
        assert_eq!(b.get("rs"), Bind::Stick { x: ja::RIGHT_X, sx: 1, y: ja::RIGHT_Y, sy: 1 });
        let mut raw = RawPad::default();
        raw.axes[ja::TRIGGER_RIGHT as usize] = 0.8;
        assert!((b.axis(&raw, ja::TRIGGER_RIGHT) - 0.8).abs() < 1e-6, "RT reads again");
        let odd = r#"{"lt":{"axis":5,"sign":1},"rt":{"button":7},"ls":{"x":0,"sx":1,"y":1,"sy":-1},"rs":{"x":3,"sx":1,"y":2,"sy":1}}"#;
        let mut b = Bindings::new();
        assert!(b.from_json(odd));
        assert_eq!((b.get("lt"), b.get("rt")), (Bind::Axis { axis: 5, sign: 1 }, Bind::Button(7)));
        assert_eq!((b.get("ls"), b.get("rs")), (Bind::Stick { x: 0, sx: 1, y: 1, sy: -1 }, Bind::Stick { x: 3, sx: 1, y: 2, sy: 1 }));
    }

    #[test]
    fn turned_faces_are_named_by_the_button_they_are_on() {
        vu_sim::fixes::set("hints_name_bound_buttons", true);
        let mut b = Bindings::new();
        assert!(!b.faces_turned());
        assert_eq!(b.face_letter("a"), "A");
        b.swap("a", "b");
        b.swap("x", "y");
        assert!(!b.faces_turned());
        assert_eq!(b.face_letter("a"), "A");
        let mut t = Bindings::new();
        t.map.insert("a", Bind::Button(jb::X));
        t.map.insert("b", Bind::Button(jb::Y));
        t.map.insert("x", Bind::Button(jb::B));
        t.map.insert("y", Bind::Button(jb::A));
        assert!(t.faces_turned());
        assert_eq!([t.face_letter("a"), t.face_letter("b"), t.face_letter("x"), t.face_letter("y")], ["X", "Y", "B", "A"]);
    }

    #[test]
    fn defaults_are_the_standard_layout_and_json_round_trips() {
        let mut b = Bindings::new();
        let mut raw = RawPad::default();
        raw.buttons[jb::A as usize] = true;
        raw.axes[ja::TRIGGER_RIGHT as usize] = 0.7;
        assert!(b.pressed(&raw, jb::A));
        assert!((b.axis(&raw, ja::TRIGGER_RIGHT) - 0.7).abs() < 1e-6);
        let j = b.to_json();
        let mut c = Bindings::new();
        c.swap("x", "y");
        assert!(c.from_json(&j));
        assert!(c.standard("x", "y"));
        assert_eq!(c.to_json(), j);
        assert!(!b.from_json("[1]"));
    }

    #[test]
    fn an_axis_bound_to_a_button_presses_with_hysteresis() {
        let mut b = Bindings::new();
        b.map.insert("a", Bind::Axis { axis: 4, sign: 1 });
        let ev = |v| PadEvent::Motion { device: 0, axis: 4, value: v };
        assert_eq!(b.translate(ev(0.7)), Some(PadEvent::Button { device: 0, index: jb::A, pressed: true }));
        assert_eq!(b.translate(ev(0.5)), None);
        assert_eq!(b.translate(ev(0.3)), Some(PadEvent::Button { device: 0, index: jb::A, pressed: false }));
    }
}
