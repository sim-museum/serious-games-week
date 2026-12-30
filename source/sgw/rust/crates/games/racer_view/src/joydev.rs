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

