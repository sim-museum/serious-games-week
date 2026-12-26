// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_pad::bind::{Binds, Cmd, Half, Kind, Live, Src};
use iq_pad::evdev::DevClass;
use std::path::{Path, PathBuf};

pub const CMDS: &[Cmd] = &[
    Cmd { id: "pitch", label: "Pitch (elevator)", kind: Kind::Axis, prompt: "pull the stick back" },
    Cmd { id: "roll", label: "Roll (ailerons)", kind: Kind::Axis, prompt: "move the stick to the right" },
    Cmd { id: "rudder", label: "Rudder", kind: Kind::Axis, prompt: "push the right rudder pedal (or twist the stick to the right)" },
    Cmd { id: "throttle", label: "Throttle", kind: Kind::Lever, prompt: "push the throttle forward (open)" },
    Cmd { id: "throttle2", label: "Throttle, second engine", kind: Kind::Lever, prompt: "push its lever forward (open)" },
    Cmd { id: "prop", label: "Prop pitch", kind: Kind::Lever, prompt: "push the prop pitch lever forward" },
    Cmd { id: "fire", label: "Fire guns (trigger)", kind: Kind::Button, prompt: "pull the trigger" },
    Cmd { id: "bombs", label: "Drop bombs", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "view_cockpit", label: "View: cockpit", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "view_outside", label: "View: outside", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "view_chase", label: "View: chase", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "padlock", label: "View: padlock on the nearest enemy", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "padlock_grid", label: "View: quick padlock in the sight square (S)", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "padlock_view", label: "View: the padlocked aircraft from outside (Ctrl+F6)", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "turn_left", label: "Turn the view left", kind: Kind::Button, prompt: "push the hat to the left" },
    Cmd { id: "turn_right", label: "Turn the view right", kind: Kind::Button, prompt: "push the hat to the right" },
    Cmd { id: "turn_up", label: "Turn the view up", kind: Kind::Button, prompt: "push the hat up" },
    Cmd { id: "turn_down", label: "Turn the view down", kind: Kind::Button, prompt: "push the hat down" },
    Cmd { id: "look_back", label: "Look back", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "look_left", label: "Look left", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "look_right", label: "Look right", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "look_up", label: "Look up", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "look_forward", label: "Look forward", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "gear", label: "Undercarriage up / down", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "flaps_up", label: "Flaps up", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "flaps_down", label: "Flaps down", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "brakes", label: "Wheel brakes (held)", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "start_engine", label: "Start the engine (Ctrl+S)", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "engine_mgmt", label: "Engine management simple / complex (Alt+M)", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "help", label: "Start help (Ctrl+H)", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "radio", label: "Radio messages (R)", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "map", label: "Map (M)", kind: Kind::Button, prompt: "press its button" },
    Cmd { id: "pause", label: "Pause (P)", kind: Kind::Button, prompt: "press its button" },
];

pub const TITLE: &str = "Combat Flight Sim 1940";
pub const TEST_ENVS: &[&str] = &["BOB_TEST_PADS"];
pub const BOB_CONTROLS: &str = "BOB_CONTROLS";

pub fn conf_path(settings_dir: &Path) -> PathBuf { settings_dir.join("controls.conf") }

fn non_hat(l: &Live) -> Vec<u16> { l.axes.iter().map(|a| a.code).filter(|c| !(0x10..=0x17).contains(c)).collect() }

pub fn defaults(lives: &[Live]) -> Binds {
    let rank = |l: &Live| match l.class { DevClass::Stick | DevClass::Wheel => Some(0), DevClass::Pad => Some(2), DevClass::Unknown => None };
    let Some(i) = (0..lives.len()).filter(|i| rank(&lives[*i]).is_some()).min_by_key(|i| rank(&lives[*i])) else { return Binds::default() };
    let l = &lives[i];
    let ax = non_hat(l);
    let mut b = Binds::default();
    let axis = |b: &mut Binds, id: &str, code: Option<&u16>, half: Half, invert: bool| if let Some(c) = code { b.assign(id, l, Src::Axis { dev: 0, code: *c, half }, Some(invert)); };
    let btn = |b: &mut Binds, id: &str, code: Option<u16>| if let Some(c) = code { if l.buttons.contains(&c) { b.assign(id, l, Src::Button { dev: 0, code: c }, None); } };
    let hat = |b: &mut Binds| if l.axes.iter().any(|a| a.code == 0x10) && l.axes.iter().any(|a| a.code == 0x11) {
        for (id, code, half) in [("turn_left", 0x10, Half::Neg), ("turn_right", 0x10, Half::Pos), ("turn_up", 0x11, Half::Neg), ("turn_down", 0x11, Half::Pos)] {
            b.assign(id, l, Src::Axis { dev: 0, code, half }, None);
        }
    };
    if l.class == DevClass::Pad {
        let has = |c: u16| ax.contains(&c).then_some(c);
        axis(&mut b, "roll", has(0).as_ref(), Half::Full, false);
        axis(&mut b, "pitch", has(1).as_ref(), Half::Full, false);
        axis(&mut b, "rudder", has(3).as_ref(), Half::Full, false);
        axis(&mut b, "throttle", has(4).as_ref(), Half::Full, true);
        for (id, c) in [("fire", 0x130), ("padlock", 0x133), ("bombs", 0x13b), ("start_engine", 0x134), ("help", 0x13a)] { btn(&mut b, id, Some(c)); }
        hat(&mut b);
    } else {
        axis(&mut b, "roll", ax.first(), Half::Full, false);
        axis(&mut b, "pitch", ax.get(1), Half::Full, false);
        if ax.len() >= 4 {
            axis(&mut b, "rudder", ax.get(2), Half::Full, false);
            axis(&mut b, "throttle", ax.get(3), Half::Full, true);
        } else if ax.len() == 3 {
            axis(&mut b, "throttle", ax.get(2), Half::Full, true);
        }
        let nth = |n: usize| l.buttons.get(n).copied();
        btn(&mut b, "fire", nth(0));
        btn(&mut b, "padlock", nth(2));
        btn(&mut b, "bombs", nth(7));
        hat(&mut b);
    }
    for o in lives.iter().filter(|o| o.id != l.id) {
        let oax = non_hat(o);
        match iq_pad::bind::kind_word(o.class, &o.name, o.axes.len(), o.buttons.len()) {
            "Throttle" => if let Some(c) = oax.first() { b.assign("throttle", o, Src::Axis { dev: 0, code: *c, half: Half::Full }, Some(true)); },
            "Rudder pedals" => if let Some(c) = oax.iter().find(|c| **c == 5).or(oax.first()) { b.assign("rudder", o, Src::Axis { dev: 0, code: *c, half: Half::Full }, Some(false)); },
            _ => {}
        }
    }
    b
}

pub fn open(settings_dir: &Path) -> iq_pad::bind::Session {
    iq_pad::bind::Session::open(Path::new("/dev/input"), &conf_path(settings_dir), TEST_ENVS, TITLE, CMDS, |_| None, Box::new(defaults))
}

pub const REQUIRED: &[&str] = &["pitch", "roll"];

#[derive(Clone, Debug, PartialEq)]
pub enum Calib {
    Saved,
    Automatic,
    Problem(String),
}

impl Calib {
    pub fn ok(&self) -> bool {
        !matches!(self, Calib::Problem(_))
    }
}

pub fn calibration_with(settings_dir: &Path, present: &dyn Fn(&iq_pad::bind::DevRef) -> bool) -> Calib {
    match Binds::load(&conf_path(settings_dir)).filter(|b| !b.is_empty()) {
        None => Calib::Automatic,
        Some(b) => match b.problem(CMDS, REQUIRED, present) {
            None => Calib::Saved,
            Some(p) => Calib::Problem(p),
        },
    }
}

pub fn calibration(settings_dir: &Path) -> Calib {
    let stand_ins: Option<Vec<String>> = TEST_ENVS.iter().find_map(|e| std::env::var_os(e).filter(|v| !v.is_empty())).map(|f| {
        std::fs::read_to_string(f).unwrap_or_default().lines().filter_map(|l| l.split('\t').next()).map(|s| s.trim().to_string()).collect()
    });
    calibration_with(settings_dir, &|d| match &stand_ins {
        Some(ids) => ids.contains(&d.id),
        None => iq_pad::bind::plugged_in(d),
    })
}

pub fn env_of(settings_dir: &Path) -> Option<(String, String)> {
    let p = conf_path(settings_dir);
    Binds::load(&p).filter(|b| !b.is_empty()).map(|_| (BOB_CONTROLS.to_string(), p.to_string_lossy().into_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use iq_pad::evdev::{AbsAxis, Caps, Evdev, BTN_JOYSTICK};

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
    fn a_stick_before_a_pad_and_its_throttle_opens_forward() {
        let mut lives = vec![live("pad"), live("stick")];
        let b = defaults(&lives);
        assert_eq!(b.devs[0].id, "evdev:/by-id/stick");
        assert_eq!(b.map.get("rudder"), Some(&Src::Axis { dev: 0, code: 5, half: Half::Full }));
        assert_eq!(b.map.get("turn_left"), Some(&Src::Axis { dev: 0, code: 0x10, half: Half::Neg }));
        let thr = CMDS.iter().find(|c| c.id == "throttle").unwrap();
        let slots = b.slots(&lives);
        lives[1].set_axis(6, -1.0);
        assert!(b.read(thr, &slots, &lives) > 0.99, "the throttle forward (the axis's low end) is open");
        lives[1].set_axis(6, 1.0);
        assert!(b.read(thr, &slots, &lives) < 0.01);
        let p = defaults(&lives[..1]);
        assert_eq!(p.map.get("fire"), Some(&Src::Button { dev: 0, code: 0x130 }));
        assert_eq!(p.map.get("start_engine"), Some(&Src::Button { dev: 0, code: 0x134 }));
        assert_eq!(p.map.get("throttle"), Some(&Src::Axis { dev: 0, code: 4, half: Half::Full }));
    }

    #[test]
    fn every_command_id_is_one_the_game_knows() {
        let game = ["pitch", "roll", "rudder", "throttle", "throttle2", "prop", "fire", "bombs", "view_cockpit", "view_outside", "view_chase", "padlock", "padlock_grid", "padlock_view", "turn_left", "turn_right", "turn_up", "turn_down",
                    "look_back", "look_left", "look_right", "look_up", "look_forward", "gear", "flaps_up", "flaps_down", "brakes", "start_engine", "engine_mgmt", "help", "radio", "map", "pause"];
        assert_eq!(CMDS.iter().map(|c| c.id).collect::<Vec<_>>(), game.to_vec());
    }
}
