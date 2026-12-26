// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{build, ground::Ground, tab::Tab, walls::{ContactCfg, Solids}};
use std::path::Path;

pub struct TrackGlue {
    pub ground: Ground, pub solids: Solids, pub contact: ContactCfg, pub tab: Tab,
    pub classic: crate::classic::ClassicWalls, pub walls: Option<crate::classicwall::WallTable>,
    pub obstacles: Option<crate::obstacles::Obstacles>,
}

impl TrackGlue {
    pub fn load(data_root: &Path, track: &str, tab: &Path) -> Result<TrackGlue, String> {
        let tab = Tab::read(tab)?;
        let td = build::TrackData::load(data_root, track)?;
        let cfg = tab.cfg();
        let alt = racer_data::trk::trk_altitude(&td.trk)?;
        let (aligned0, aligned) = build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, cfg.monza)?;
        let (_t0, terrain) = td.terrain(cfg.monza, &aligned);
        let roadhat = build::road_hat(&td.mesh, cfg.monza);
        let kerbhat = build::kerb_hat(&td.mesh);
        let ground = Ground::build(cfg, terrain, &aligned, alt, roadhat, kerbhat, tab.tris("objground"), 1);
        let (solids, contact) = (tab.solids(), tab.contact_cfg());
        let classic = crate::classic::ClassicWalls::new(&aligned0, &aligned);
        let walls = tab.0.contains_key("cw.cfg").then(|| crate::classicwall::WallTable::from_tab(&tab));
        let obstacles = crate::obstacles::Obstacles::from_tab(&tab, solids.cfg.carlf, solids.cfg.carw, walls.as_ref().map_or(0.3, |w| w.pen));
        Ok(TrackGlue { ground, solids, contact, tab, classic, walls, obstacles })
    }

    pub fn load_built(data_root: &Path, track: &str, glue: &Path) -> Result<TrackGlue, String> { Self::load_built_opt(data_root, track, Some(glue)) }

    pub fn load_built_opt(data_root: &Path, track: &str, glue: Option<&Path>) -> Result<TrackGlue, String> {
        use crate::{objects, solids_build, wallbuild};
        use crate::walls::{Solid, Solids, WallCfg};
        let data = match glue { Some(g) => Tab::read(g)?, None => Tab(std::collections::HashMap::new()) };
        let td = build::TrackData::load(data_root, track)?;
        let flags = objects::Flags::for_dir(track);
        let roadhat = build::road_hat(&td.mesh, flags.monza);
        let kerbhat = build::kerb_hat(&td.mesh);
        let cfg = crate::ground::GroundCfg { monza: flags.monza, roadhat_is_terrain0: roadhat.is_none(), ..Default::default() };
        let alt = racer_data::trk::trk_altitude(&td.trk)?;
        let (aligned0, aligned) = build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, flags.monza)?;
        let (_t0, terrain) = td.terrain(flags.monza, &aligned);
        let t0 = build::terrain0(&td.mesh, &td.bandtag, flags.monza);
        let mut ground = Ground::build(cfg, terrain, &aligned, alt, roadhat, kerbhat, None, 1);
        let curved = build::curved_mesh(&td.mesh, &td.bandtag, flags.monza, &aligned);
        let (mut zlo, mut zhi) = (f32::INFINITY, f32::NEG_INFINITY);
        for t in &curved { for p in &t.p { zlo = zlo.min(p[2]); zhi = zhi.max(p[2]); } }
        let files = objects::Files::open(&data_root.join(track))?;
        let objs = objects::Objects::load(&files, &td.tdo, flags, &ground, &aligned, (zlo, zhi));
        let (built, objground) = {
            let roadhat_ref = ground.roadhat.as_ref().unwrap_or(&t0);
            let rules = objects::Rules { o: &objs, g: &ground, roadhat_is_terrain0: ground.roadhat.is_none(), roadhat: roadhat_ref };
            let built = solids_build::build_solids(&rules);
            let drawn = objs.drawn(&rules, &aligned, &files);
            (built, objs.objground(&drawn))
        };
        ground.objground = if data.0.contains_key("objground") { data.tris("objground") } else { objground };
        let (mut solids, mut boxes) = (built.solids, built.boxes);
        let rail_lo = solids.len() + 1;
        for q in data.0.get("rail.boxes").map(|v| v.as_slice()).unwrap_or(&[]).chunks_exact(5) { solids.push(Solid { x: q[0], z: q[1], r: q[2].max(q[3]), soft: false }); boxes.push(Some((q[2], q[3], q[4]))); }
        let rail_hi = solids.len();
        let solids = Solids { cfg: WallCfg::default(), solids, boxes, rail_lo, rail_hi };
        let classic = crate::classic::ClassicWalls::new(&aligned0, &aligned);
        let walls = wallbuild::build_wall_table(&td.trk, &classic, &curved, ground.roadhat.as_ref())?;
        let obstacles = crate::obstacles::Obstacles::from_tab(&data, solids.cfg.carlf, solids.cfg.carw, wallbuild::PEN);
        Ok(TrackGlue { ground, solids, contact: crate::walls::ContactCfg::default(), tab: data, classic, walls: Some(walls), obstacles })
    }
}
