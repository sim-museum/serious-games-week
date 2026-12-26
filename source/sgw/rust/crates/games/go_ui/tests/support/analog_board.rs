// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]

use go::sgf::Colour;
use go_ui::analog::{PITCH_X, PITCH_Y};
use iq_vision::calib::{calibrate, Calibration, Surface};
use iq_vision::synth::{effects, Item, Scene, View};
use iq_vision::{Pt, Rgb};
use std::collections::BTreeMap;

pub const PITCH: f64 = 22.0;
pub const MARGIN: f64 = 30.0;
pub const CAM_H: f64 = 700.0;
pub const PPM: f64 = 4.0;

pub fn px(n: usize) -> usize {
    match n {
        0..=9 => 480,
        10..=13 => 600,
        _ => 760,
    }
}

pub fn scene_mm(n: usize) -> f64 {
    (n - 1) as f64 * PITCH + 2.0 * MARGIN
}

pub fn view(n: usize) -> View {
    View::tilted(px(n), px(n), 14.0, 0.08)
}

fn scene(n: usize) -> Scene {
    let mut s = Scene::new(scene_mm(n), scene_mm(n));
    s.cloth = [70, 60, 50];
    s.items.push(Item::GoGrid { origin: Pt::new(MARGIN, MARGIN), lines: n, pitch_mm: PITCH });
    s
}

pub fn corners_px(n: usize) -> [Pt; 4] {
    let h = view(n).homography(&scene(n));
    let e = MARGIN + (n - 1) as f64 * PITCH;
    [Pt::new(MARGIN, MARGIN), Pt::new(e, MARGIN), Pt::new(e, e), Pt::new(MARGIN, e)].map(|p| h.apply(p))
}

pub fn calibration(n: usize) -> Calibration {
    let side = px(n);
    calibrate("fake", Surface::GoBoard { lines: n as u8 }, corners_px(n), (side, side), (n - 1) as f64 * PITCH_X, (n - 1) as f64 * PITCH_Y, CAM_H)
        .expect("calibrates")
}

#[derive(Clone, Debug, Default)]
pub struct Spoil {
    pub noise: f64,
    pub light: f64,
    pub hand: Option<((i32, i32), f64)>,
    pub glare: Vec<((i32, i32), f64)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Real {
    pub n: usize,
    pub stones: BTreeMap<(i32, i32), Colour>,
}

pub fn point_mm(n: usize, p: (i32, i32)) -> Pt {
    let row = (n as i32 - 1 - p.1) as f64;
    Pt::new(MARGIN + p.0 as f64 * PITCH, MARGIN + row * PITCH)
}

pub fn gp(s: &str) -> (i32, i32) {
    go::sgf::Move::from_gtp(s, Colour::B).and_then(|m| m.coords).unwrap_or_else(|| panic!("a point: {s}"))
}

impl Real {
    pub fn new(n: usize) -> Real {
        Real { n, stones: BTreeMap::new() }
    }
    pub fn put(&mut self, s: &str, c: Colour) {
        self.stones.insert(gp(s), c);
    }
    pub fn lift(&mut self, s: &str) {
        self.stones.remove(&gp(s));
    }

    pub fn render(&self, sp: &Spoil) -> Rgb {
        let n = self.n;
        let mut s = scene(n);
        for (&p, &c) in &self.stones {
            let j = ((p.0 * 7919 + p.1 * 104_729) % 100) as f64 / 100.0 - 0.5;
            let m = point_mm(n, p);
            s.items.push(Item::Stone { centre: Pt::new(m.x + j * 2.4, m.y - j * 1.8), black: c == Colour::B, diameter_mm: 21.5 });
        }
        let v = view(n);
        let h = v.homography(&s);
        let mut img = s.render(&v, PPM);
        let pitch_px = h.apply(point_mm(n, (1, 0))).dist(h.apply(point_mm(n, (0, 0))));
        for &(p, strength) in &sp.glare {
            effects::glare(&mut img, h.apply(point_mm(n, p)), pitch_px * 0.5, strength);
        }
        if let Some((p, size)) = sp.hand {
            effects::hand(&mut img, h.apply(point_mm(n, p)), size, 2.2);
        }
        if sp.light > 0.0 {
            let w = img.width as f64;
            for y in 0..img.height {
                for x in 0..img.width {
                    let f = sp.light * (0.9 + 0.2 * x as f64 / w);
                    let i = (y * img.width + x) * 3;
                    for k in 0..3 {
                        img.data[i + k] = (img.data[i + k] as f64 * f).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
        if sp.noise > 0.0 {
            img = effects::blur(&img, 1);
            effects::noise(&mut img, sp.noise, 7 + self.stones.len() as u64);
        }
        img
    }
}
