// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]

use iq_vision::calib::{calibrate, Calibration, Surface};
use iq_vision::sheet::disc_for;
use iq_vision::synth::{effects, Item, Scene, View};
use iq_vision::{Pt, Rgb};
use kramnik::analog::piece_of_marker;
use kramnik::{Color, Kind, Move};
use kramnik_ui::analog::{table_square, top_mm};

pub const SQ: f64 = 40.0;
pub const MARGIN: f64 = 12.0;
pub const SCENE: f64 = 8.0 * SQ + 2.0 * MARGIN;
pub const CAM_H: f64 = 700.0;
pub const PX: usize = 1200;
pub const PPM: f64 = 6.0;

pub fn view() -> View {
    View::tilted(PX, PX, 14.0, 0.08)
}

fn scene() -> Scene {
    let mut s = Scene::new(SCENE, SCENE);
    s.cloth = [70, 60, 50];
    s.items.push(Item::ChessBoard { origin: Pt::new(MARGIN, MARGIN), square_mm: SQ });
    s
}

pub fn corners_px() -> [Pt; 4] {
    let h = view().homography(&scene());
    let e = MARGIN + 8.0 * SQ;
    [Pt::new(MARGIN, MARGIN), Pt::new(e, MARGIN), Pt::new(e, e), Pt::new(MARGIN, e)].map(|p| h.apply(p))
}

pub fn calibration() -> Calibration {
    calibrate("fake", Surface::ChessBoard, corners_px(), (PX, PX), 8.0 * SQ, 8.0 * SQ, CAM_H).expect("calibrates")
}

#[derive(Clone, Debug, Default)]
pub struct Spoil {
    pub noise: f64,
    pub light: f64,
    pub hand: Option<(usize, f64)>,
    pub hide: Vec<usize>,
}

fn cap_at(sq: usize, id: usize, rot: u8) -> (Pt, Pt) {
    let t = table_square(rot, sq);
    let (r, c) = ((t / 8) as f64, (t % 8) as f64);
    let j = ((sq * 7919 + id * 104_729) % 100) as f64 / 100.0 - 0.5;
    let g = Pt::new(MARGIN + (c + 0.5) * SQ + j * 4.0, MARGIN + (r + 0.5) * SQ - j * 3.0);
    let h = top_mm(piece_of_marker(id).expect("a piece").kind);
    let k = CAM_H / (CAM_H - h);
    let m = Pt::new(SCENE / 2.0, SCENE / 2.0);
    (g, Pt::new(m.x + (g.x - m.x) * k, m.y + (g.y - m.y) * k))
}

pub fn render(ids: &[Option<usize>; 64], rot: u8, sp: &Spoil) -> Rgb {
    let mut s = scene();
    let mut caps = Vec::new();
    for sq in 0..64 {
        let Some(id) = ids[sq] else { continue };
        let p = piece_of_marker(id).expect("a piece");
        let (g, cap) = cap_at(sq, id, rot);
        let side = if p.kind == Kind::P { 10.0 } else { 12.0 };
        let j = ((sq * 31 + id * 17) % 100) as f64 / 100.0 - 0.5;
        s.items.push(Item::Stone { centre: g, black: p.color == Color::B, diameter_mm: 30.0 });
        s.items.push(Item::Stone { centre: cap, black: false, diameter_mm: disc_for(side) });
        s.items.push(Item::Marker { id, centre: cap, side_mm: side, angle: j * 1.4 });
        caps.push((sq, cap, side));
    }
    let v = view();
    let h = v.homography(&s);
    let mut img = s.render(&v, PPM);
    for &(sq, cap, side) in &caps {
        if sp.hide.contains(&sq) {
            let p = h.apply(cap);
            let half = side * 3.4 / 2.0;
            effects::cover(&mut img, (p.x - half * 1.2) as usize, (p.y - half * 1.2) as usize, (p.x + 0.1 * half) as usize, (p.y + half * 1.2) as usize, [238, 238, 238]);
        }
    }
    if let Some((sq, size)) = sp.hand {
        let t = table_square(rot, sq);
        let p = h.apply(Pt::new(MARGIN + ((t % 8) as f64 + 0.5) * SQ, MARGIN + ((t / 8) as f64 + 0.5) * SQ));
        effects::hand(&mut img, p, size, 2.2);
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
        effects::noise(&mut img, sp.noise, 7 + sp.hide.len() as u64);
    }
    img
}

#[derive(Clone, Debug)]
pub struct Real {
    pub ids: [Option<usize>; 64],
}

impl Real {
    pub fn new() -> Real {
        Real { ids: kramnik::analog::start_markers() }
    }
    pub fn play(&mut self, m: &Move, pawn_stays: bool) {
        let id = self.ids[m.frm as usize].take();
        if let Some(e) = m.ep {
            self.ids[e as usize] = None;
        }
        self.ids[m.to as usize] = match (m.promo, pawn_stays) {
            (Some(_), false) => Some(if id.is_some_and(|i| i < 24) { 40 } else { 44 }),
            _ => id,
        };
    }
    pub fn carry(&mut self, from: usize, to: usize) {
        self.ids[to] = self.ids[from].take();
    }
}

pub fn sq(name: &str) -> usize {
    (0..64).find(|&i| kramnik::sqname(i) == name).expect("a square")
}
