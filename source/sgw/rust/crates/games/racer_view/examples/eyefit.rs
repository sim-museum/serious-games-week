// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use bevy::math::Vec3;
use racer_view::meshbuild::Part;
fn v(a: Vec3) -> String { format!("[{:.4},{:.4},{:.4}]", a.x, a.y, a.z) }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = std::path::PathBuf::from(&a[1]);
    let cache = racer_view::cars::cache_dir();
    let lot = racer_view::cars::load_car(&root, &cache, &racer_view::cars::YOU).unwrap();
    for car in &a[2..] {
        let e = racer_view::cars::entrants_in(&root, &cache, car, 0).unwrap();
        let m = racer_view::cars::load_car(&root, &cache, &e.you).unwrap();
        let t = racer_view::view::team_for(&root, &cache, &e.you, Some(&m), &lot);
        let (i, seat, pitch) = match &t { Some(t) => (&t.interior, t.seat, t.view.pitch), None => (lot.interior.as_ref().unwrap(), Vec3::ZERO, 0.0) };
        let base = Vec3::from(lot.body_off) + seat;
        let ax = i.sw_axis.normalize();
        let mut rim = 0.0f32;
        for p in &i.steer { for q in &p.pos { let d = Vec3::from(*q) - i.sw_center; rim = rim.max((d - ax * d.dot(ax)).length()); } }
        if std::env::var_os("EYEFIT_STEER").is_some() { for p in &i.steer { let mut r: Vec<f32> = p.pos.iter().map(|q| { let d = Vec3::from(*q) - i.sw_center; (d - ax * d.dot(ax)).length() }).collect(); r.sort_by(|a, b| a.partial_cmp(b).unwrap()); let n = r.len(); if n > 0 { eprintln!("{car} steer {} n {} r q10 {:.3} q50 {:.3} q90 {:.3} max {:.3}", p.tex, n, r[n / 10], r[n / 2], r[9 * n / 10], r[n - 1]); } } }
        let tx = t.as_ref().map_or(&lot.textures, |t| &t.textures);
        let mut rim_px = 0.0f32;
        for p in &i.steer {
            let Some(tex) = tx.texture(&p.tex) else { continue };
            let corner = p.pos.iter().map(|q| { let d = Vec3::from(*q) - i.sw_center; (d - ax * d.dot(ax)).length() }).fold(0.0f32, f32::max);
            let (w, h) = (tex.w as f32, tex.h as f32);
            let mut rs: Vec<f32> = Vec::new();
            for y in 0..tex.h { for x in 0..tex.w { if tex.px[(4 * (y * tex.w + x) + 3) as usize] > 128 { rs.push((((x as f32 + 0.5) / w - 0.5).powi(2) + ((y as f32 + 0.5) / h - 0.5).powi(2)).sqrt() * 2.0); } } }
            rs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            if let Some(k) = rs.get(rs.len().saturating_sub(1 + rs.len() / 500)) { rim_px = rim_px.max(corner / 2f32.sqrt() * k); }
        }
        if rim_px > 0.0 { rim = rim_px; }
        let mut dials = Vec::new();
        if let Some(d) = &i.tach { dials.push(("tach".to_string(), d.c, d.right.length())); }
        for (k, d) in &i.dials { dials.push((format!("dial{k}"), d.c, d.right.length())); }
        for (n, _, d) in &i.team_dials { dials.push((n.to_string(), d.c, d.right.length())); }
        let ds: Vec<String> = dials.iter().map(|(n, c, r)| format!("{{\"n\":\"{n}\",\"c\":{},\"r\":{:.4}}}", v(*c), r)).collect();
        let glass: Vec<&Part> = i.mirrors.iter().filter(|p| p.tex.eq_ignore_ascii_case(i.glass_tex)).collect();
        let ms: Vec<String> = glass.iter().map(|p| { let pts: Vec<String> = p.pos.iter().map(|q| v(Vec3::from(*q))).collect(); format!("[{}]", pts.join(",")) }).collect();
        let mt: Vec<String> = i.mirrors.iter().map(|p| format!("\"{}\"", p.tex)).collect();
        let ty: Vec<String> = m.wheelspec.iter().take(2).map(|(wx, wz, _, r, hw)| format!("{{\"c\":{},\"r\":{:.4},\"hw\":{:.4}}}", v(Vec3::new(*wx, *r, *wz) - base), r, hw)).collect();
        println!("{{\"car\":\"{car}\",\"name\":\"{}\",\"eye\":{},\"seat\":{},\"pitch\":{},\"body_off\":{},\"sw_c\":{},\"sw_ax\":{},\"rim\":{:.4},\"dials\":[{}],\"mirror_tex\":[{}],\"glass\":[{}],\"tyres\":[{}]}}",
            t.as_ref().map_or("Lotus".to_string(), |t| t.name.clone()), v(Vec3::from(racer_view::interior::EYE_MESH)), v(seat), pitch, v(Vec3::from(m.body_off)), v(i.sw_center), v(ax), rim, ds.join(","), mt.join(","), ms.join(","), ty.join(","));
    }
}
