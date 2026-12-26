// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::mip::Rgba;
use racer_data::folder::Folder;
use racer_data::parse3do::{parse_3do_bytes, ParseOpts};
use std::path::Path;
use std::rc::Rc;

pub const RADIUS: f32 = 2500.0;

pub struct Panel { pub tex: String, pub pos: Vec<[f32; 3]>, pub uv: Vec<[f32; 2]> }
pub struct Horizon {
    pub panels: Vec<Panel>,
    pub k: f32,
    pub key_sky: bool,
}

pub fn ring_tint(track: &str) -> [f32; 3] {
    match crate::bake::track_key(track) {
        "monza" => [1.17, 1.15, 1.11],
        "watglen" => [1.24, 1.15, 1.03],
        "spa" => [1.10, 1.13, 1.05],
        "nurburgring" => [1.02, 1.05, 1.00],
        "skidpad" => [1.0, 1.0, 1.0],
        _ => [1.10, 1.10, 1.10],
    }
}

pub fn load(folder: &Folder) -> Option<Horizon> {
    let b = folder.file("horiz.3do")?;
    let parsed = parse_3do_bytes(&b, Path::new("horiz.3do"), &ParseOpts::default()).ok()?;
    let tris: Vec<_> = parsed.mesh.tris.iter().filter(|t| !t.tex.is_empty() && t.p.iter().all(|q| (q[0] * q[0] + q[1] * q[1]).sqrt() < 1e6)).collect();
    if tris.is_empty() { return None; }
    let key_sky = !tris.iter().any(|t| t.tex.eq_ignore_ascii_case("sky"));
    let rmax = tris.iter().flat_map(|t| t.p.iter()).map(|q| (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt()).fold(0.0f32, f32::max);
    let k = RADIUS / rmax;
    let mut by: Vec<Panel> = Vec::new();
    for t in tris {
        let i = match by.iter().position(|p| p.tex == t.tex) { Some(i) => i, None => { by.push(Panel { tex: t.tex.clone(), pos: vec![], uv: vec![] }); by.len() - 1 } };
        for v in 0..3 { by[i].pos.push([k * t.p[v][0], k * t.p[v][2], -k * t.p[v][1]]); by[i].uv.push(t.uv[v]); }
    }
    Some(Horizon { panels: by, k, key_sky })
}

pub fn guessed_ring(folder: &Folder) -> Option<Horizon> {
    if folder.texture("horiz0").is_none() || folder.texture("horiz1").is_none() { return None; }
    let n = 12;
    let (e_lo, band_hi, vtop) = ((-6.0f32).to_radians(), 6.0f32.to_radians(), 0.40f32);
    let (h_lo, h_hi) = (RADIUS * e_lo.tan(), RADIUS * band_hi.tan());
    let dth = 2.0 * std::f32::consts::PI / n as f32;
    let mut panels = Vec::new();
    for i in 0..n {
        let tex = format!("horiz{i}");
        if folder.texture(&tex).is_none() { continue; }
        let (t0, t1) = (i as f32 * dth, (i + 1) as f32 * dth);
        let (x0, z0, x1, z1) = (RADIUS * t0.cos(), RADIUS * t0.sin(), RADIUS * t1.cos(), RADIUS * t1.sin());
        let pos = vec![[x0, h_lo, z0], [x1, h_lo, z1], [x1, h_hi, z1], [x0, h_lo, z0], [x1, h_hi, z1], [x0, h_hi, z0]];
        let uv = vec![[0.0, 1.0], [1.0, 1.0], [1.0, vtop], [0.0, 1.0], [1.0, vtop], [0.0, vtop]];
        panels.push(Panel { tex, pos, uv });
    }
    Some(Horizon { panels, k: 0.0, key_sky: false })
}

pub fn texture(folder: &Folder, tex: &str) -> Option<Rc<Rgba>> { folder.texture(tex) }

#[cfg(test)]
mod tests {
    #[test]
    fn the_tints_are_the_grades_and_a_track_without_one_gets_the_neutral() {
        assert_eq!(super::ring_tint("watglen"), [1.24, 1.15, 1.03]);
        assert_eq!(super::ring_tint("spa67"), [1.10, 1.13, 1.05]);
        assert_eq!(super::ring_tint("zandvoort"), [1.10; 3]);
    }
}
