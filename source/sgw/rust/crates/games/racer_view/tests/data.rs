// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_view::{bake, cars, track};
use std::path::PathBuf;

fn root() -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var("RACER_DATA").ok()?);
    p.join("tracks").is_dir().then_some(p)
}

#[test]
fn monza_loads_with_objects_and_textures() {
    let Some(r) = root() else { eprintln!("no RACER_DATA; skipped"); return };
    let t = track::load_track(&r, "monza", true).unwrap();
    let tris: usize = t.main.iter().map(|p| p.pos.len() / 3).sum();
    assert!(tris > 5000, "main mesh has {tris} triangles");
    assert!(!t.objects.is_empty());
    let baked = bake::bake_static(&t, &bake::grade("monza"));
    let missing: Vec<&str> = baked.iter().map(|p| p.tex.strip_suffix(bake::OBJ_SUFFIX).unwrap_or(&p.tex)).filter(|n| !n.is_empty() && t.folder.texture(n).is_none()).collect();
    assert!(missing.is_empty(), "textures not found: {missing:?}");
    for p in &baked {
        assert_eq!(p.pos.len(), p.nrm.len());
        assert_eq!(p.pos.len(), p.uv.len());
        assert_eq!(p.pos.len(), p.col.len());
        assert!(p.col.iter().all(|c| c.iter().all(|v| (0.0..=1.0).contains(v))));
    }
}

#[test]
fn the_field_loads_with_wheels_on_the_road() {
    let Some(r) = root() else { eprintln!("no RACER_DATA; skipped"); return };
    let cache = std::env::temp_dir().join("racer_view_test_cache");
    for spec in std::iter::once(&cars::YOU).chain(cars::FIELD.iter()) {
        let m = cars::load_car(&r, &cache, spec).unwrap();
        let tris: usize = m.body.iter().map(|p| p.pos.len() / 3).sum();
        assert!(tris > 500, "{}: {tris} triangles", spec.name);
        let ymin = m.body.iter().flat_map(|p| p.pos.iter()).map(|v| v[1] + m.body_off[1]).fold(f32::INFINITY, f32::min);
        assert!((-0.1..0.6).contains(&ymin), "{}: underside at {ymin}", spec.name);
        for (x, z, _, r, hw) in m.wheelspec { assert!(r > 0.25 && r < 0.45 && hw > 0.05 && z.abs() > 0.5 && x.abs() < 2.0, "{}: wheel {x} {z} {r} {hw}", spec.name); }
        eprintln!("{} body_off {:?} wheels {:?}", spec.name, m.body_off, m.wheelspec.map(|w| (w.0, w.1, w.3)));
        assert!(m.wheelspec[0].1 < 0.0 && m.wheelspec[1].1 > 0.0, "left wheels are at -z");
    }
}

#[test]
fn the_ring_back_straight_has_ground_seen_from_above() {
    let Some(r) = root() else { eprintln!("no RACER_DATA; skipped"); return };
    let t = track::load_track(&r, "nurburgring", true).unwrap();
    assert!(!t.sec.is_empty(), "the Ring's landmass sections are split out");
    let cross_y = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
    let inside = |p: (f32, f32), a: [f32; 3], b: [f32; 3], c: [f32; 3]| {
        let s = |u: [f32; 3], v: [f32; 3]| (v[0] - u[0]) * (p.1 - u[2]) - (v[2] - u[2]) * (p.0 - u[0]);
        let (d1, d2, d3) = (s(a, b), s(b, c), s(c, a));
        (d1 >= 0.0 && d2 >= 0.0 && d3 >= 0.0) || (d1 <= 0.0 && d2 <= 0.0 && d3 <= 0.0)
    };
    let shows = |p: (f32, f32)| {
        let flat = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| { let n = (b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0]); n.abs() > 1e-3 };
        t.road.iter().any(|q| q.pos.chunks_exact(3).any(|v| flat(v[0], v[1], v[2]) && inside(p, v[0], v[1], v[2])))
            || t.sec.iter().any(|q| q.pos.chunks_exact(3).any(|v| cross_y(v[0], v[1], v[2]) < 0.0 && inside(p, v[0], v[1], v[2])))
    };
    let probes = [(-1229.0, 2565.0), (-1137.0, 2475.0), (-1045.0, 2387.0), (-957.0, 2303.0), (-929.0, 2277.0), (-911.0, 2261.0)];
    let holes: Vec<_> = probes.iter().filter(|p| !shows(**p)).collect();
    assert!(holes.is_empty(), "no ground seen from above at {holes:?}");
}
