// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{Session, SessionOpts};
use std::path::PathBuf;

fn roots() -> (PathBuf, PathBuf) {
    (PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into())),
     PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into())))
}

fn flat_out(track: &str, car: &str, brake: f64, secs: f64) -> (i64, f64) {
    let (tracks, packd) = roots();
    let mut s = Session::from_data(&tracks, &tracks, track, Some(&packd.join(format!("{track}.glue"))), car, 0, SessionOpts::default()).unwrap();
    let c = &s.player.car.set;
    eprintln!("{track} {car}: shift_rpm {} car_kr {} final {} gears {:?} rw_r {} car_box {:?} auto55 {:?} classic_box {} classic_auto {}", c.shift_rpm, c.car_kr, c.final_, (1..=c.ngears()).map(|g| c.gearratio(g)).collect::<Vec<_>>(), c.rw_r, c.car_box, c.auto55_ref, c.classic_box_avail, c.classic_auto);
    let (mut top, mut kmh) = (0, 0.0);
    let t0 = s.player.car.t;
    let mut next_log = 0.0;
    while s.player.car.t - t0 < secs {
        let mut i = s.autodrive_next();
        if s.player.car.t - t0 > 1.0 {
            i.throttle = 1.0;
            i.brake = brake;
            i.autoshift = true;
        }
        s.step(&i);
        let pc = &s.player.car;
        if pc.gear > top {
            top = pc.gear;
        }
        kmh = pc.v * 3.6;
        if pc.t - t0 >= next_log {
            next_log += 1.0;
            eprintln!("  {track} {car} brake {brake}: t {:5.1} gear {} {:6.1} km/h rpm {:6.0} in-gear rpm {:6.0}", pc.t - t0, pc.gear, kmh, pc.rpm, s.rpm_in_gear(pc.gear));
        }
    }
    (top, kmh)
}

#[test]
fn the_automatic_box_shifts_up_flat_out_at_spa_the_ring_and_the_glen() {
    let mut bad = vec![];
    for (track, car) in [("spa67", "55s5"), ("nurburg", "55s5"), ("watglen", "55s5"), ("watglen", "Lotus"), ("spa67", "Lotus")] {
        let (top, kmh) = flat_out(track, car, 0.0, 14.0);
        if top < 3 {
            bad.push(format!("{track} {car}: the automatic box reached gear {top} at {kmh:.0} km/h"));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
