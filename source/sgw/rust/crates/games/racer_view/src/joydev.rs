// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::input::DeviceFrame;
use racer_launcher::evdev::{DevClass, Evdev};
use std::path::Path;

pub struct JoyDev { dev: Option<Evdev>,  multi: Option<Multi>, pub name: String, pub class: DevClass, pub naxes: usize,  pub rest: Vec<f64>,
                     pub axis_codes: Vec<u16>, pub btn_codes: Vec<u16>,
                     pub steer_name: String }

struct Multi { lives: Vec<iq_pad::bind::Live>, binds: iq_pad::bind::Binds, slots: Vec<Option<usize>> }

impl JoyDev {
    pub fn from_controls(dir: &Path, binds: iq_pad::bind::Binds) -> Option<JoyDev> {
        JoyDev::from_controls_on(iq_pad::bind::open_all(dir, racer_launcher::controls::TEST_ENVS), binds)
    }
    pub fn from_controls_on(lives: Vec<iq_pad::bind::Live>, binds: iq_pad::bind::Binds) -> Option<JoyDev> {
        let slots = binds.slots(&lives);
        let used: Vec<usize> = slots.iter().flatten().copied().collect();
        if used.is_empty() || binds.is_empty() { return None; }
        let labels = iq_pad::bind::device_labels(&lives);
        let mut names: Vec<String> = used.iter().map(|i| labels[*i].clone()).collect();
        names.dedup();
        let steer = binds.map.get("steer").and_then(|s| slots.get(s.dev()).copied().flatten()).map(|i| &lives[i]);
        let class = steer.map_or(DevClass::Stick, |l| l.class);
        let steer_name = steer.map(|l| l.name.clone()).unwrap_or_default();
        let (rest, _) = racer_launcher::controls::synth(&binds, &slots, &lives);
        Some(JoyDev { dev: None, multi: Some(Multi { lives, binds, slots }), name: names.join(" + "), class, naxes: rest.len(), rest, axis_codes: vec![], btn_codes: vec![], steer_name })
    }
    pub fn controls(&self) -> Option<(racer_launcher::calib::JoyMap, racer_launcher::controls::Extra)> { self.multi.as_ref().map(|m| racer_launcher::controls::synth_map(&m.binds)) }
    pub fn pick(dir: &Path, preferred: &str) -> Option<JoyDev> {
        let dev = racer_launcher::evdev::pick(devices(dir).into_iter().map(|(_, d)| d).collect(), preferred)?;
        Some(JoyDev::of(dev))
    }
    pub fn pick_id(dir: &Path, id: &str) -> Option<JoyDev> { pick_id_in(devices(dir), id) }
    fn of(dev: Evdev) -> JoyDev {
        JoyDev { name: dev.caps.name.clone(), class: dev.class, naxes: dev.state.axes.len(), rest: dev.state.axes.clone(), axis_codes: dev.caps.axes().iter().map(|a| a.code).collect(), btn_codes: dev.caps.buttons(), dev: Some(dev), multi: None, steer_name: String::new() }
    }
    pub fn lives_mut(&mut self) -> Option<&mut Vec<iq_pad::bind::Live>> { self.multi.as_mut().map(|m| &mut m.lives) }
    pub fn pad_map(&self) -> Option<racer_launcher::calib::JoyMap> {
        (self.class == DevClass::Pad).then(|| racer_launcher::calib::JoyMap::pad_default(&self.axis_codes, &self.btn_codes))
    }
    pub fn button_label(&self, i: i64) -> String {
        if let Some(m) = self.multi.as_ref() {
            let id = racer_launcher::controls::BUTTONS.get((i - 1).max(0) as usize).copied().unwrap_or("");
            let labels = iq_pad::bind::device_labels(&m.lives);
            return m.binds.map.get(id).and_then(|s| m.slots.get(s.dev()).copied().flatten().map(|l| iq_pad::bind::src_text(s, &m.lives[l], &labels[l]))).unwrap_or_else(|| format!("button {i}"));
        }
        match (self.class == DevClass::Pad).then(|| racer_launcher::calib::JoyMap::pad_button_name(&self.btn_codes, i)).flatten() { Some(n) => format!("{n} on the gamepad"), None => format!("button {i}") }
    }
    pub fn first(dir: &Path) -> Option<JoyDev> { JoyDev::pick(dir, "") }
    pub fn poll(&mut self) -> DeviceFrame {
        if let Some(m) = self.multi.as_mut() {
            for l in m.lives.iter_mut() { l.poll(); }
            let (axes, buttons) = racer_launcher::controls::synth(&m.binds, &m.slots, &m.lives);
            return DeviceFrame { axes, buttons };
        }
        match self.dev.as_mut() { Some(d) => { let j = d.poll(); DeviceFrame { axes: j.axes, buttons: j.buttons } } None => DeviceFrame::default() }
    }
}

pub fn pick_id_in(devs: Vec<(String, Evdev)>, id: &str) -> Option<JoyDev> {
    devs.into_iter().find(|(i, _)| i == id).map(|(_, d)| JoyDev::of(d))
}

pub fn devices(dir: &Path) -> Vec<(String, Evdev)> {
    if let Some(f) = std::env::var_os("RACER_TEST_PADS").filter(|f| !f.is_empty()) {
        return test_pads(Path::new(&f));
    }
    let by_id = racer_launcher::evdev::by_id_ids(Path::new(racer_launcher::evdev::BY_ID_DIR));
    racer_launcher::evdev::scan(dir).into_iter().map(|d| (racer_launcher::evdev::seat_id(&d.path, &by_id), d)).collect()
}

fn test_pads(list: &Path) -> Vec<(String, Evdev)> {
    iq_pad::bind::test_pads(list).into_iter().filter(|(_, d)| d.caps.class().is_some()).map(|(id, d)| (id, Evdev::from_inner(d, None))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_device_is_no_controller() {
        assert!(JoyDev::first(Path::new("/nonexistent-dir-for-the-test")).is_none());
        assert!(JoyDev::pick_id(Path::new("/nonexistent-dir-for-the-test"), "evdev:/dev/input/by-id/none").is_none());
    }

    #[test]
    fn a_seat_reads_its_own_stick_even_when_both_sticks_have_one_name() {
        use racer_launcher::evdev::{event_bytes, AbsAxis, Caps, BTN_JOYSTICK, EV_ABS, EV_SYN};
        let stick = |x: i32| {
            let caps = Caps { name: "Same Stick".into(), abs: vec![AbsAxis { code: 0, min: 0, max: 1023, value: 512 }, AbsAxis { code: 1, min: 0, max: 1023, value: 512 }], keys: (0..12).map(|k| BTN_JOYSTICK + k).collect(), ff: false };
            let mut b = Vec::new();
            for (t, c, v) in [(EV_ABS, 0, x), (EV_SYN, 0, 0)] { b.extend_from_slice(&event_bytes(t, c, v)); }
            Evdev::from_inner(iq_pad::evdev::Evdev::from_reader(Path::new("x"), caps, Box::new(std::io::Cursor::new(b))).unwrap(), None)
        };
        let two = || vec![("evdev:/by-id/a".to_string(), stick(0)), ("evdev:/by-id/b".to_string(), stick(1023))];
        let mut a = pick_id_in(two(), "evdev:/by-id/a").unwrap();
        let mut b = pick_id_in(two(), "evdev:/by-id/b").unwrap();
        assert!(a.poll().axes[0] < -0.9 && b.poll().axes[0] > 0.9, "each seat reads its own stick");
        assert!(pick_id_in(two(), "gilrs:1").is_none(), "an id that names neither: no stick (the keyboard), never the first one found");
    }

    #[test]
    fn a_joystick_before_a_gamepad_before_the_keyboard() {
        let dir = std::env::temp_dir().join(format!("racer-default-device-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ev = dir.join("none.ev");
        std::fs::write(&ev, b"").unwrap();
        let with = |lines: &[(&str, &str)]| {
            let list = dir.join("pads.txt");
            std::fs::write(&list, lines.iter().enumerate().map(|(i, (n, k))| format!("evdev:/by-id/{i}\t{n}\t{}\t{k}\n", ev.display())).collect::<String>()).unwrap();
            let pick = |pref: &str| racer_launcher::evdev::pick(test_pads(&list).into_iter().map(|(_, d)| d).collect(), pref).map(|d| (d.caps.name.clone(), d.class));
            (pick(""), pick("Flight stick"))
        };
        let (got, _) = with(&[]);
        assert_eq!(got, None, "nothing plugged in: the keyboard");
        let (got, _) = with(&[("Racing pedals", "pedals")]);
        assert_eq!(got, None, "pedals alone are no joystick: the keyboard");
        let (got, _) = with(&[("Racing pedals", "pedals"), ("Microsoft X-Box 360 pad", "pad")]);
        assert_eq!(got, Some(("Microsoft X-Box 360 pad".into(), DevClass::Pad)), "a gamepad (it rumbles: no wheel)");
        let (got, pref) = with(&[("Microsoft X-Box 360 pad", "pad"), ("Flight stick", "")]);
        assert_eq!(got, Some(("Flight stick".into(), DevClass::Stick)), "a stick before the pad");
        assert_eq!(pref.map(|p| p.0), Some("Flight stick".into()));
        let (got, pref) = with(&[("Microsoft X-Box 360 pad", "pad"), ("Flight stick", ""), ("Steering wheel", "wheel")]);
        assert_eq!(got, Some(("Steering wheel".into(), DevClass::Wheel)), "a wheel first");
        assert_eq!(pref.map(|p| p.0), Some("Flight stick".into()), "the calibrated one while it is plugged in");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn assigned_controls_drive_from_a_wheel_pedals_and_a_shifter_at_once() {
        use iq_pad::bind::{Binds, Half, Src};
        let dir = std::env::temp_dir().join(format!("racer-assigned-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ev = dir.join("none.ev");
        std::fs::write(&ev, b"").unwrap();
        let list = dir.join("pads.txt");
        std::fs::write(&list, format!("evdev:/by-id/w\tWheel X\t{0}\twheel\nevdev:/by-id/p\tPedals Y\t{0}\tpedals\nevdev:/by-id/s\tShifter Z\t{0}\tshifter\n", ev.display())).unwrap();
        let lives = || iq_pad::bind::test_pads(&list).into_iter().map(|(id, d)| iq_pad::bind::Live::new(id, d)).collect::<Vec<_>>();
        let l = lives();
        let mut b = Binds::default();
        b.assign("steer", &l[0], Src::Axis { dev: 0, code: 0, half: Half::Full }, Some(false));
        b.assign("throttle", &l[1], Src::Axis { dev: 0, code: 9, half: Half::Full }, Some(false));
        b.assign("brake", &l[1], Src::Axis { dev: 0, code: 10, half: Half::Full }, Some(false));
        b.assign("shift_up", &l[2], Src::Button { dev: 0, code: racer_launcher::evdev::BTN_JOYSTICK + 1 }, None);
        b.assign("view", &l[2], Src::Button { dev: 0, code: racer_launcher::evdev::BTN_JOYSTICK + 7 }, None);
        let b = Binds::parse(&b.to_text("test"));
        let mut j = JoyDev::from_controls_on(lives(), b).expect("the three are plugged in");
        assert_eq!(j.name, "Wheel + Pedals + Shifter / buttons");
        assert_eq!(j.class, DevClass::Wheel, "the steering controller's kind");
        let (m, x) = j.controls().unwrap();
        let mut st = crate::input::InputState::new(m, None, false);
        st.extra = x;
        {
            let lv = j.lives_mut().unwrap();
            lv[0].set_axis(0, -1.0);
            lv[1].set_axis(9, 1.0);
            lv[2].set_button(racer_launcher::evdev::BTN_JOYSTICK + 1, true);
            lv[2].set_button(racer_launcher::evdev::BTN_JOYSTICK + 7, true);
        }
        let f = j.poll();
        let i = st.read(0.016, &crate::input::Keys::default(), Some(&f), None);
        assert!(i.steer > 0.95, "left is +1 in the race: {}", i.steer);
        assert!(i.throttle > 0.95 && i.brake < 0.01, "throttle {} brake {}", i.throttle, i.brake);
        assert!(i.shift_up && i.toggle_view, "the shifter's buttons: {i:?}");
        assert_eq!(j.button_label(st.map.up_btn), "Shifter / buttons: button 2");
        let mut none = Binds::default();
        none.dev_index("evdev:/by-id/gone", "Gone");
        none.map.insert("steer".into(), Src::Axis { dev: 0, code: 0, half: Half::Full });
        assert!(JoyDev::from_controls_on(lives(), none).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_gamepad_drives_with_its_own_map() {
        let dir = std::env::temp_dir().join(format!("racer-pad-map-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ev = dir.join("pad.ev");
        let mut b = Vec::new();
        for (t, c, v) in [(3u16, 0u16, -32768i32), (3, 5, 255), (1, 0x137, 1), (1, 0x13b, 1), (0, 0, 0)] { b.extend_from_slice(&racer_launcher::evdev::event_bytes(t, c, v)); }
        std::fs::write(&ev, &b).unwrap();
        let list = dir.join("pads.txt");
        std::fs::write(&list, format!("evdev:/by-id/p\tMicrosoft X-Box 360 pad\t{}\tpad\n", ev.display())).unwrap();
        let (_, d) = test_pads(&list).pop().unwrap();
        let mut j = JoyDev::of(d);
        let m = j.pad_map().expect("a pad has its map");
        assert_eq!((m.steer.axis, m.throttle.axis, m.brake.axis, m.up_btn, m.dn_btn, m.pause_btn), (1, 6, 3, 6, 5, 8));
        let rest = m.apply(&j.rest, &[0; 11]);
        assert_eq!((rest.1, rest.2), (0.0, 0.0), "at rest: no throttle and no brake (the triggers rest at -1)");
        let f = j.poll();
        let (st, thr, brk, _, up, _) = m.apply(&f.axes, &f.buttons);
        assert!(st > 0.9 && thr > 0.99 && brk == 0.0 && up, "steer {st} throttle {thr} brake {brk} up {up}");
        assert_eq!(j.button_label(m.autoshift_btn), "Y on the gamepad");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
