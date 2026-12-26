// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::glue_ground::GlueGround;
use std::path::PathBuf;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (data, track, glue) = (PathBuf::from(&a[2]), a[3].clone(), PathBuf::from(&a[4]));
    let tracks = if data.join("tracks").is_dir() { data.join("tracks") } else { data.clone() };
    let gg = GlueGround::from_glue(&tracks, &track, &glue).expect("ground");
    let g = gg.tables();
    match a[1].as_str() {
        "road" => {
            let lat: f64 = a[5].parse().unwrap(); let (s0, s1, st): (f64, f64, f64) = (a[6].parse().unwrap(), a[7].parse().unwrap(), a[8].parse().unwrap());
            println!("== road lat={lat} s={s0}..{s1} step {st}  (LAPLEN={:.2}, .trk lap={:.2}, sscale={:.5}, cal on={} sign={} off={:.4})", g.laplen, g.alt.total, g.cal.sscale, g.cal.on, g.cal.sign, g.cal.off);
            let np = g.trksurf.pos.len(); let ld = &g.trksurf.lapdist;
            let mut s = s0;
            while s <= s1 + 1e-9 {
                let hs = g.alt.height(s * g.cal.sscale, g.cal.sign * lat) + g.cal.off;
                let (hc, hr, cf) = (g.trk_corr(s, lat), g.trk_road(s, lat), g.trk_conf(s, lat));
                let ii = racer_data::trk::searchsortedlast(ld, s).clamp(1, np);
                let e = if ii == np { g.trksurf.lap_length } else { ld[ii] };
                let ff = ((s - ld[ii - 1]) / (e - ld[ii - 1]).max(1e-6)).clamp(0.0, 1.0);
                let (pa, pb, pq) = (g.trksurf.pos[ii - 1], g.trksurf.pos[ii % np], g.trksurf.perp[ii - 1]);
                let (wx, wz) = (pa[0] + (pb[0] - pa[0]) * ff + lat * pq[0], pa[2] + (pb[2] - pa[2]) * ff + lat * pq[2]);
                let gm = g.terrain.hat3d(wx, wz, f64::INFINITY);
                let gr = g.ground_road(wx, wz);
                println!("   s={s:<8.2} spline={hs:<7.3} corr={hc:<7.3} road(s,lat)={hr:<7.3} conf={cf:<6.3} | mesh={:<8.3} driven={:<7.3}", if gm.2 { gm.0 } else { f64::NAN }, gr.0);
                s += st;
            }
        }
        "log" => {
            let td = racer_glue::build::TrackData::load(&tracks, &track).expect("track data");
            const VERTICAL: [&str; 7] = ["wiref_s", "hayba_s", "hayba_t", "hayba_e", "armco_s", "armco_t", "armco_e"];
            let tris: Vec<racer_data::trihat::Tri> = td.mesh.iter().filter(|t| !VERTICAL.contains(&t.tex.to_lowercase().as_str()))
                .map(|t| { let g = |v: [f32; 3]| [v[0] as f64, v[2] as f64, v[1] as f64]; racer_data::trihat::Tri { a: g(t.p[0]), b: g(t.p[1]), c: g(t.p[2]) } }).collect();
            eprintln!("raw tris {} first {:?}", tris.len(), tris.first().map(|t| t.a));
            let raw = racer_data::trihat::TriangleHAT::new(tris, 20.0).unwrap();
            let (_a0, aligned) = racer_glue::build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, false).expect("aligned");
            let curved = racer_glue::build::curved_mesh(&td.mesh, &td.bandtag, false, &aligned);
            let ctris: Vec<racer_data::trihat::Tri> = curved.iter().filter(|t| !VERTICAL.contains(&t.tex.to_lowercase().as_str()))
                .map(|t| { let g = |v: [f32; 3]| [v[0] as f64, v[2] as f64, v[1] as f64]; racer_data::trihat::Tri { a: g(t.p[0]), b: g(t.p[1]), c: g(t.p[2]) } }).collect();
            let cur = racer_data::trihat::TriangleHAT::new(ctris, 20.0).unwrap();
            let refoff: f64 = std::env::var("R6_REF").ok().and_then(|t| t.parse().ok()).unwrap_or(0.0); let txt = std::fs::read_to_string(&a[5]).unwrap();
            for l in txt.lines() {
                let v: Vec<f64> = l.split_whitespace().map(|x| x.parse().unwrap()).collect();
                let (t, x, z, y, zref) = (v[0], v[2], v[3], v[4], v[5]);
                let zs: f64 = std::env::var("R6_ZSIGN").ok().and_then(|t| t.parse().ok()).unwrap_or(-1.0); let z = zs * z; let q = g.trksurf.hat(x, z, false);
                let m = g.terrain.hat3d(x, z, y + refoff);
                let r = g.ground_road(x, z);
                let d = raw.hat3d(x, if std::env::var("R6_RAWNEG").is_ok() { -z } else { z }, y + refoff); let dh = if d.2 { d.0 } else { f64::NAN }; let c = cur.hat3d(x, z, y + refoff); let ch = if c.2 { c.0 } else { f64::NAN };
                let th = v[16]; let rf = y + 1.5;
                let tilt = |h: &dyn Fn(f64, f64) -> Option<f64>| -> (f64, f64) {
                    let (fx, fz, lx, lz) = (th.cos(), th.sin(), -th.sin(), th.cos());
                    let p = match (h(x + fx * 1.5, z + fz * 1.5), h(x - fx * 1.5, z - fz * 1.5)) { (Some(a), Some(b)) => ((a - b).atan2(3.0)).clamp(-0.4363, 0.4363), _ => 0.0 };
                    let r = match (h(x + lx * 1.3, z + lz * 1.3), h(x - lx * 1.3, z - lz * 1.3)) { (Some(a), Some(b)) => ((a - b).atan2(2.6)).clamp(-0.4363, 0.4363), _ => 0.0 };
                    (p.to_degrees(), r.to_degrees()) };
                let (pj, rj) = tilt(&|qx, qz| { let h = g.terrain.hat3d(qx, qz, rf); h.2.then_some(h.0) });
                let (pv, rv) = tilt(&|qx, qz| { let h = raw.hat3d(qx, qz, rf); h.2.then_some(h.0) });
                println!("{t:.4} ld={:.2} lat={:.3} y={y:.4} zref={zref:.4} mesh={:.4} road={:.4} y-mesh={:.4} zref-mesh={:.4} drawn={dh:.4} y-drawn={:.4} curved={ch:.4} y-curved={:.4} pitchJ={pj:.2} pitchV={pv:.2} rollJ={rj:.2} rollV={rv:.2}", q.lapdist, q.lateral, if m.2 { m.0 } else { f64::NAN }, r.0, y - m.0, zref - m.0, y - dh, y - ch);
            }
        }
        _ => eprintln!("road|log"),
    }
}
