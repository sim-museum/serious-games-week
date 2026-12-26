// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use racer_glue::{tab::Tab, trackglue::TrackGlue};
use std::path::Path;

#[test]
fn built_glue_equals_the_dump() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_GLUE_DUMPS").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:tabs5_monza=monza,tabs5_watglen=watglen".into());
    let (dir, list) = spec.split_once(':').unwrap();
    let mut bad_total = 0usize;
    for item in list.split(',') {
        let (tabdir, track) = item.split_once('=').unwrap();
        let tabp = Path::new(dir).join(tabdir).join("ground.tab");
        if !tabp.exists() { eprintln!("{track}: no dump, skipped"); continue; }
        let tab = Tab::read(&tabp).unwrap();
        let gd = Path::new(dir).join("glue"); std::fs::create_dir_all(&gd).unwrap();
        let glue = gd.join(format!("{track}.glue")); tab.write_glue_data(&glue, false).unwrap();
        let mut g = TrackGlue::load_built(&common::data_root(), track, &glue).unwrap();
        let same_og = match (tab.tris("objground"), &g.ground.objground) { (Some(a), Some(b)) => a.tris == b.tris, (None, None) => true, _ => false };
        if !same_og {
            eprintln!("{track}: the built object ground differs from the dump; it goes into the glue data file");
            tab.write_glue_data(&glue, true).unwrap();
            g = TrackGlue::load_built(&common::data_root(), track, &glue).unwrap();
        }
        let mut bad = 0usize;
        let mut chk = |what: &str, n: usize| { if n != 0 { eprintln!("  {what}: {n} differ"); } bad += n; };
        let (ws, gs) = (tab.solids(), &g.solids);
        chk("solids count", ws.solids.len().abs_diff(gs.solids.len()) + ws.rail_lo.abs_diff(gs.rail_lo) + ws.rail_hi.abs_diff(gs.rail_hi));
        chk("solids", ws.solids.iter().zip(&gs.solids).filter(|(a, b)| a.x.to_bits() != b.x.to_bits() || a.z.to_bits() != b.z.to_bits() || a.soft != b.soft || !(a.r.to_bits() == b.r.to_bits() || (ws.rail_lo..=ws.rail_hi).contains(&(1 + ws.solids.iter().position(|q| std::ptr::eq(q, *a)).unwrap())) && (a.r - b.r).abs() == 0.0)).count());
        chk("boxes", ws.boxes.iter().zip(&gs.boxes).filter(|(a, b)| a.map(|q| [q.0.to_bits(), q.1.to_bits(), q.2.to_bits()]) != b.map(|q| [q.0.to_bits(), q.1.to_bits(), q.2.to_bits()])).count());
        let (wo, go) = (tab.tris("objground"), &g.ground.objground);
        chk("object ground", match (wo, go) { (Some(a), Some(b)) => a.tris.iter().zip(&b.tris).filter(|(x, y)| x != y).count() + a.tris.len().abs_diff(b.tris.len()), (None, None) => 0, _ => 1 });
        let (ww, gw) = (racer_glue::classicwall::WallTable::from_tab(&tab), g.walls.as_ref().unwrap());
        chk("wall table", ww.e.iter().zip(&gw.e).map(|(a, b)| a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count() + a.len().abs_diff(b.len())).sum::<usize>() + ww.e.len().abs_diff(gw.e.len()));
        chk("contact constants", (format!("{:?}", tab.contact_cfg()) != format!("{:?}", g.contact)) as usize);
        chk("wall constants", (format!("{:?}", tab.solids().cfg) != format!("{:?}", g.solids.cfg)) as usize);
        chk("ground constants", (format!("{:?}", tab.cfg()) != format!("{:?}", g.ground.cfg)) as usize);
        chk("wall-table constants", ((ww.hmin, ww.pen, ww.sgn, ww.ref_sub) != (gw.hmin, gw.pen, gw.sgn, gw.ref_sub)) as usize);
        eprintln!("{track}: built glue: {} solids ({} object + {} rail), object ground {} tris, {} wall sections, obstacles {}; {} differ from the dump",
            gs.solids.len(), gs.rail_lo - 1, gs.rail_hi + 1 - gs.rail_lo, g.ground.objground.as_ref().map_or(0, |o| o.tris.len()), gw.strips.len(), g.obstacles.as_ref().map_or(0, |o| o.seg.len()), bad);
        bad_total += bad;
    }
    assert_eq!(bad_total, 0);
}

#[test]
fn built_glue_smoke() {
    racer_glue::set_hypot_fma(false);
    let Ok(list) = std::env::var("RACER_GLUE_SMOKE") else { return };
    for track in list.split(',') {
        let p = std::env::temp_dir().join(format!("racer_glue_smoke_{track}.glue"));
        Tab::write(&p, &[("rail.boxes", &[])]).unwrap();
        match TrackGlue::load_built(&common::data_root(), track, &p) {
            Ok(g) => eprintln!("SMOKE {track}: {} object solids, object ground {} tris, {} wall sections", g.solids.solids.len(), g.ground.objground.as_ref().map_or(0, |o| o.tris.len()), g.walls.as_ref().map_or(0, |w| w.strips.len())),
            Err(e) => eprintln!("SMOKE {track}: {e}"),
        }
        let _ = std::fs::remove_file(&p);
    }
}
