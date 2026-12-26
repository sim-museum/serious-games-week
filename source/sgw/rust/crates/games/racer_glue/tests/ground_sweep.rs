// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_glue::{ground::*, tab::Tab};
use std::path::Path;
mod common;

fn same(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }

#[test]
fn ground_sweep_matches_julia() {
    racer_glue::set_hypot_fma(false);
    let spec = std::env::var("RACER_GROUND_SWEEP").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue:monza,watglen".into());
    let (dir, tracks) = spec.split_once(':').unwrap();
    let mut total = 0u64; let mut bad = 0u64;
    for track in tracks.split(',') {
        let (sp, tabp) = (Path::new(dir).join(format!("sweep_{track}.bin")), Path::new(dir).join(format!("tabs_{track}/ground.tab")));
        if !sp.exists() || !tabp.exists() { eprintln!("{track}: no sweep or tables, skipped"); continue; }
        let tab = Tab::read(&tabp).unwrap();
        let g = if std::env::var("RACER_GROUND_DUMPED").is_ok() { tab.ground(common::trk_alt(track)) } else { common::rebuilt(track, &tab) };
        let d = std::fs::read(&sp).unwrap();
        let v: Vec<f64> = d.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
        let (mut n, mut b, mut off, mut holds, mut grass, mut road_ok, mut kerb, mut obj, mut nan_in) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
        for r in v.chunks_exact(20) {
            n += 1;
            let mut st = PlayerGround { last_z: r[4], on_track: r[5] != 0.0, player_g: r[3], hdg: r[2], guard_hits: 0 };
            let o = g.groundz_phys(&mut st, r[0], r[1]);
            let (rh, rok) = g.ground_road(r[0], r[1]);
            let ai = g.groundz_ai(r[0], r[1]);
            let mu = g.wheel_mu(r[13], r[14], r[15], r[16], r[17], r[18]);
            let ok = same(o as f64, r[6]) && same(st.player_g, r[7]) && same(st.last_z, r[8]) && st.on_track == (r[9] != 0.0)
                && (rok == (r[11] != 0.0)) && (!rok || same(rh, r[10])) && same(ai as f64, r[12]) && same(mu, r[19]);
            if !ok { b += 1; if b <= 10 { eprintln!("{track} case {n}: x {} z {} hdg {}: gp {o} {} {} {} | road ({rh},{rok}) | ai {ai} | mu {mu}  vs {:?}", r[0], r[1], r[2], st.player_g, st.last_z, st.on_track, &r[6..20]); } }
            if o.is_nan() { off += 1 } if st.guard_hits > 0 { holds += 1 } if mu != 1.0 { grass += 1 } if rok { road_ok += 1 }
            if g.kerbhat.as_ref().is_some_and(|k| k.hat3d(r[0], r[1], f64::INFINITY).2) { kerb += 1 }
            if !rok && !ai.is_nan() { obj += 1 } if r[3].is_nan() { nan_in += 1 }
        }
        eprintln!("{track}: {n} queries, {b} mismatches; step-guard holds {holds}, player NaN {off}, ground_road found {road_ok}, over kerbs {kerb}, object-ground answers {obj}, wheel_mu != 1 {grass}, PLAYER_G NaN in {nan_in}");
        total += n; bad += b;
    }
    eprintln!("SWEEP TOTAL: {total} queries, {bad} mismatches");
    assert_eq!(bad, 0);
}
