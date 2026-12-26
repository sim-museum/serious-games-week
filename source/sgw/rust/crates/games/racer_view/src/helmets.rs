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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn humans_wear_their_colour_and_the_computer_white() {
        let orange = iq_sgwplay::seats::colour_rgb("orange").unwrap();
        let sky = iq_sgwplay::seats::colour_rgb("sky").unwrap();
        let violet = iq_sgwplay::seats::colour_rgb("violet").unwrap();
        assert_eq!(colour(default_src(0), Some(orange), None), orange);
        assert_eq!(colour(default_src(3), Some(orange), None), WHITE);
        let p = People { drivers: vec![(6, "Bo".into(), Some(sky)), (7, "Cy".into(), None)], mine: Some(violet), ..Default::default() };
        assert_eq!(colour(HelmetSrc::Mine, Some(orange), Some(&p)), violet);
        assert_eq!(colour(HelmetSrc::Person(6), None, Some(&p)), sky);
        assert_eq!(colour(HelmetSrc::Person(7), None, Some(&p)), WHITE, "not heard yet: white");
        assert_eq!(colour(HelmetSrc::Ai, Some(orange), Some(&p)), WHITE);
    }
    #[test]
    fn a_replay_places_its_helmets_by_pose() {
        let o = iq_sgwplay::seats::colour_rgb("orange");
        let s = iq_sgwplay::seats::colour_rgb("sky");
        let by_car = [o, None, None, s];
        assert_eq!(fixed_from_cars(4, &[], &by_car), vec![HelmetSrc::Fixed(o.unwrap()), HelmetSrc::Ai, HelmetSrc::Ai, HelmetSrc::Fixed(s.unwrap())]);
        assert_eq!(fixed_from_cars(3, &[usize::MAX, 2, 0], &by_car), vec![HelmetSrc::Fixed(o.unwrap()), HelmetSrc::Fixed(s.unwrap()), HelmetSrc::Ai]);
        assert_eq!(fixed_from_cars(2, &[], &[]), vec![HelmetSrc::Ai, HelmetSrc::Ai]);
        assert_eq!(parse_key("#ff8000"), Some((255, 128, 0)));
        assert_eq!(parse_key(""), None);
        assert_eq!(parse_key("sky"), s);
    }
}
