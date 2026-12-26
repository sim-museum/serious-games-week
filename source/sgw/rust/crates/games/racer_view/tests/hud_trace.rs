// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_view::frames;
use racer_view::hud::*;

fn at(t: f64) -> Option<Hud> {
    let frames_ = racer_sim::trace::read(&std::path::PathBuf::from(std::env::var("RACER_TRACE").ok()?)).ok()?;
    let i = frames::nearest(&frames_, t)?;
    Some(Hud::from_world(&racer_sim::world::World::from_frame(&frames_[i]).ok()?, None))
}

#[test]
fn the_race_record_gives_the_clock_and_the_list() {
    let Some(h) = at(55.65) else { eprintln!("no RACER_TRACE; skipped"); return };
    assert!(h.is_race && h.go && !h.done);
    assert_eq!((h.laps, h.laps_r, h.nai), (0, 1, 6));
    assert_eq!(h.secs.len(), 5);
    assert!((h.sec_now[0] - 54.70).abs() < 0.01, "sector 1 time {}", h.sec_now[0]);
    assert!(h.sec_now[1].is_nan());
    assert_eq!(h.stand.len(), 7);
    assert_eq!(h.stand.iter().position(|e| e.0 == 0), Some(1), "P2");
    assert!(h.stand.windows(2).all(|p| p[0].1 >= p[1].1), "best first");
    assert!((h.kmh - 3.6 * 0.0).abs() < 400.0 && h.gear >= 1);
    let f = Font::load();
    assert_eq!(band_px(&f, &h), 188.0);
    let mut c = Canvas::new(1280, 720); let mut hh = h.clone(); hh.smoke = true; draw(&mut c, &f, &hh);
    assert_eq!(c.at(5, 187), [0.0, 0.0, 0.0, 1.0]); assert_eq!(c.at(5, 189)[3], 0.0);
}

#[test]
fn the_gaps_are_metres_of_the_lap() {
    let Some(h) = at(25.633) else { return };
    let ppy = h.stand.iter().find(|e| e.0 == 0).unwrap().1;
    let m = |id: i64| ((h.stand.iter().find(|e| e.0 == id).unwrap().1 - ppy) * h.lap_len).round() as i64;
    assert_eq!((m(5), m(6)), (142, -11));
}
