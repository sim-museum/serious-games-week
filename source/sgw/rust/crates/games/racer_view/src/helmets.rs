// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::live::People;

pub type Rgb = (u8, u8, u8);

pub const WHITE: Rgb = (255, 255, 255);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HelmetSrc {
    Mine,
    Ai,
    Person(usize),
    Fixed(Rgb),
}

pub fn default_src(k: usize) -> HelmetSrc { if k == 0 { HelmetSrc::Mine } else { HelmetSrc::Ai } }

pub fn colour(src: HelmetSrc, mine: Option<Rgb>, people: Option<&People>) -> Rgb {
    match src {
        HelmetSrc::Mine => people.and_then(|p| p.mine).or(mine).unwrap_or(WHITE),
        HelmetSrc::Ai => WHITE,
        HelmetSrc::Person(i) => people.and_then(|p| p.drivers.iter().find(|d| d.0 == i).and_then(|d| d.2)).unwrap_or(WHITE),
        HelmetSrc::Fixed(c) => c,
    }
}

pub fn fixed_from_cars(nmodels: usize, pose_ix: &[usize], by_car: &[Option<Rgb>]) -> Vec<HelmetSrc> {
    (0..nmodels).map(|k| {
        let car = if k == 0 { 0 } else { pose_ix.get(k).map_or(k, |p| p.wrapping_add(1)) };
        by_car.get(car).copied().flatten().map_or(HelmetSrc::Ai, HelmetSrc::Fixed)
    }).collect()
}

pub fn parse_key(k: &str) -> Option<Rgb> {
    let k = k.trim();
    if k.is_empty() { return None; }
    if let Some(h) = k.strip_prefix('#') {
        if h.len() == 6 {
            let b = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
            return Some((b(0)?, b(2)?, b(4)?));
        }
        return None;
    }
    iq_sgwplay::seats::colour_rgb(k)
}

