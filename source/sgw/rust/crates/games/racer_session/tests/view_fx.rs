// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::Session;
use std::path::PathBuf;

#[test]
fn a_free_run_publishes_the_view_fields() {
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let (mut s, _frames) = Session::free_from_pack(&tracks, &tracks, &packd, "monza").unwrap();
    let mut peak = [0.0f64; 4]; let mut n = 0;
    for _ in 0..1500 {
        let inp = s.autodrive_next();
        let w = s.step(&inp);
        assert_eq!(w.view.slide.len(), 7, "you and six AI cars"); assert_eq!(w.view.ratio.len(), 7);
        assert!(w.view.slide.iter().flatten().all(|q| (0.0..=1.0).contains(q)) && w.view.ratio.iter().flatten().all(|r| r.is_finite() && *r >= 0.0));
        assert!(w.view.damage >= 0.0 && w.view.damage <= 5.0);
        for k in 0..4 { peak[k] = peak[k].max(w.view.ratio[0][k]); }
        n += 1;
    }
    eprintln!("{n} frames: your peak slide ratio per wheel {peak:?}, damage {}", s.world.view.damage);
    let names = s.world.flatten(&s.syms().to_vec());
    assert!(names.iter().all(|(k, _)| !k.starts_with("view")));
}
