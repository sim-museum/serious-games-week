// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
#[test]
fn track_glue_loads_without_julia() {
    let spec = std::env::var("RACER_GLUE_TAB").unwrap_or_else(|_| "watglen:/home/user/sgw/out/r3-glue/tabs3_watglen/ground.tab".into());
    let (track, tab) = spec.split_once(':').unwrap();
    if !std::path::Path::new(tab).exists() { eprintln!("{tab}: not there, skipped"); return; }
    let g = racer_glue::trackglue::TrackGlue::load(&common::data_root(), track, std::path::Path::new(tab)).unwrap();
    let w = g.walls.as_ref().expect("wall table"); let o = g.obstacles.as_ref().expect("obstacle table");
    eprintln!("TRACKGLUE {track}: {} solids, {} wall sections, {} obstacles, terrain {} tris", g.solids.solids.len(), w.strips.len(), o.seg.len(), g.ground.terrain.tris.len());
    assert!(g.solids.solids.len() > 100 && w.strips.len() > 10 && o.seg.len() > 100);
}
