// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use racer_glue::{build, tab::Tab};
use std::path::Path;

#[test]
fn aligned_centreline_rebuilt_matches_the_dump() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_GROUND_TABLES").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:monza,watglen".into());
    let (dir, tracks) = spec.split_once(':').unwrap();
    let (mut bad, mut n) = (0usize, 0usize);
    for track in tracks.split(',') {
        let tabp = Path::new(dir).join(format!("tabs_{track}/ground.tab"));
        if !tabp.exists() { eprintln!("{track}: no tables, skipped"); continue; }
        let tab = Tab::read(&tabp).unwrap(); let cfg = tab.cfg();
        let td = build::TrackData::load(&common::data_root(), track).unwrap();
        let got = build::aligned_centreline(&td.trk, &td.mesh, &td.bandtag, cfg.monza).unwrap();
        let want: Vec<(f64, f64)> = tab.v("aligned").chunks_exact(2).map(|c| (c[0], c[1])).collect();
        let d = if got.len() != want.len() { usize::MAX } else { got.iter().zip(&want).filter(|(a, b)| a.0.to_bits() != b.0.to_bits() || a.1.to_bits() != b.1.to_bits()).count() };
        eprintln!("{track}: ALIGNED {} nodes, {} differ", want.len(), d);
        bad += if d == usize::MAX { 1 } else { d }; n += want.len();
    }
    eprintln!("ALIGNED TOTAL: {n} nodes, {bad} differ");
    assert_eq!(bad, 0);
}
