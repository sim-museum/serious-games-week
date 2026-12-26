// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use racer_glue::{build, rails, tab::Tab};
use std::path::Path;

type Key = [u64; 5];
fn key(x: f64, z: f64, hx: f64, hz: f64, p: f64) -> Key { [x.to_bits(), z.to_bits(), hx.to_bits(), hz.to_bits(), p.to_bits()] }

#[test]
fn rail_boxes_rebuilt_match_the_dump() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_GROUND_TABLES").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:monza,watglen".into());
    let (dir, tracks) = spec.split_once(':').unwrap();
    let mut bad_total = 0usize;
    for track in tracks.split(',') {
        let tabp = Path::new(dir).join(format!("tabs_{track}/ground.tab"));
        if !tabp.exists() { eprintln!("{track}: no tables, skipped"); continue; }
        let tab = Tab::read(&tabp).unwrap(); let cfg = tab.cfg();
        let td = build::TrackData::load(&common::data_root(), track).unwrap();
        let g = common::rebuilt(track, &tab);
        let aligned = build::aligned_centreline(&td.trk, &td.mesh, &td.bandtag, cfg.monza).unwrap();
        let curved = build::curved_mesh(&td.mesh, &td.bandtag, cfg.monza, &aligned);
        eprintln!("{track}: curved mesh {} tris", curved.len());
        let t0 = build::terrain0(&td.mesh, &td.bandtag, cfg.monza);
        let rh = build::road_hat(&td.mesh, cfg.monza);
        let is0 = rh.is_none();
        let (got, st) = rails::rail_boxes(&curved, &g, rh.as_ref().unwrap_or(&t0), is0, &t0, &rails::RailCfg { mirror_old: std::env::var("RAIL_MIRROR").is_ok(), ..Default::default() });
        let s = tab.solids();
        let want: Vec<Key> = (s.rail_lo..=s.rail_hi).filter(|&k| k >= 1).map(|k| { let o = s.solids[k - 1]; let b = s.boxes[k - 1].unwrap(); key(o.x, o.z, b.0, b.1, b.2) }).collect();
        let mut gk: Vec<Key> = got.iter().map(|b| key(b.x, b.z, b.hx, b.hz, b.phi)).collect();
        let mut wk = want.clone(); gk.sort(); wk.sort();
        let (mut only_got, mut only_want) = (0usize, 0usize);
        { let ws: std::collections::HashSet<_> = wk.iter().collect(); let gs: std::collections::HashSet<_> = gk.iter().collect();
          only_got = gk.iter().filter(|k| !ws.contains(k)).count(); only_want = wk.iter().filter(|k| !gs.contains(k)).count(); }
        let near = |a: &rails::RailBox, w: &Key| { let f = |i: usize| f64::from_bits(w[i]); (a.x - f(0)).abs() < 1e-5 && (a.z - f(1)).abs() < 1e-5 && (a.hx - f(2)).abs() < 1e-5 && (a.hz - f(3)).abs() < 1e-5 && (a.phi - f(4)).abs() < 1e-7 };
        let approx = want.iter().filter(|w| got.iter().any(|b| near(b, w))).count();
        let loose = want.iter().filter(|w| got.iter().any(|b| (b.x - f64::from_bits(w[0])).abs() < 0.5 && (b.z - f64::from_bits(w[1])).abs() < 0.5)).count();
        eprintln!("{track}: {st:?}");
        eprintln!("{track}: dumped boxes matched to 1e-5: {approx}, with a built box centred within 0.5 m: {loose}");
        eprintln!("{track}: rail boxes: built {}, dumped {}, only in built {}, only in dump {}", got.len(), want.len(), only_got, only_want);
        if approx * 100 < want.len() * 90 { bad_total += 1; }
    }
    assert_eq!(bad_total, 0);
}
