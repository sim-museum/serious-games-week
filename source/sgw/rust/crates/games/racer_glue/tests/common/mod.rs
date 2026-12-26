// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::{dat, trk};
use std::path::PathBuf;
pub fn data_root() -> PathBuf { PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into())) }
pub fn trk_alt(track: &str) -> trk::TrkAlt {
    let dir = data_root().join(track);
    let datp = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase() == format!("{track}.dat")).unwrap();
    let d = dat::parse_dat(&datp, false).unwrap();
    trk::trk_altitude(d.file(format!("{track}.trk").as_bytes()).unwrap()).unwrap()
}

pub fn rebuilt(track: &str, tab: &racer_glue::tab::Tab) -> racer_glue::ground::Ground {
    let td = racer_glue::build::TrackData::load(&data_root(), track).unwrap();
    let cfg = tab.cfg();
    let aligned = racer_glue::build::aligned_centreline(&td.trk, &td.mesh, &td.bandtag, cfg.monza).unwrap();
    let (_t0, terrain) = td.terrain(cfg.monza, &aligned);
    let roadhat = racer_glue::build::road_hat(&td.mesh, cfg.monza);
    let kerbhat = racer_glue::build::kerb_hat(&td.mesh);
    racer_glue::ground::Ground::build(cfg, terrain, &aligned, trk_alt(track), roadhat, kerbhat, tab.tris("objground"), 1)
}
