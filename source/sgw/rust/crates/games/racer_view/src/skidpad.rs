// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::folder::Folder;
use crate::meshbuild::Part;
use crate::track::TrackScene;
use std::path::Path;

pub const TRACK: &str = "skidpad";
pub fn is_skidpad(track: &str) -> bool { track.eq_ignore_ascii_case(TRACK) }

pub const ASPHALT: [f32; 3] = [0.62, 0.63, 0.64];
pub const HALF: f32 = 160.0;
pub const WHITE: [f32; 3] = [0.92, 0.93, 0.96];
pub const YELLOW: [f32; 3] = [1.0, 0.92, 0.35];
pub const LABEL: [f32; 3] = [1.0, 0.95, 0.45];
pub const CONE: [f32; 3] = [0.95, 0.42, 0.10];
pub const PIT_CONE: [f32; 3] = [1.0, 0.50, 0.0];
pub const PIT_HALF: (f32, f32) = (4.0, 2.0);
pub const PIT_CONE_H: f32 = 0.75;
pub const PIT_CONE_R: f32 = 0.25;

pub const WALL_R: f32 = 130.0;
pub const WALL_T: f32 = 0.6;
pub const WALL_H: f32 = 1.0;
pub const CONCRETE: [[f32; 3]; 2] = [[0.70, 0.69, 0.66], [0.64, 0.63, 0.60]];
pub const CAP: [f32; 3] = [0.80, 0.79, 0.76];
pub fn wall_on() -> bool { wall_on_with(std::env::var("RACER_SKIDPAD_NO_WALL").ok().as_deref()) }
pub fn wall_on_with(no_wall: Option<&str>) -> bool { !no_wall.is_some_and(|v| !v.trim().is_empty() && v.trim() != "0") }

pub fn wall() -> Part {
    let mut p = Part::default();
    let seg = 408usize;
    let (ri, ro) = (WALL_R, WALL_R + WALL_T);
    let quad = |p: &mut Part, a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3], n: [f32; 3], col: [f32; 3]| {
        for v in [a, b, c, a, c, d] { p.pos.push(v); p.nrm.push(n); p.uv.push([0.0, 0.0]); p.col.push(col); }
    };
    for i in 0..seg {
        let (a0, a1) = (2.0 * std::f32::consts::PI * i as f32 / seg as f32, 2.0 * std::f32::consts::PI * (i + 1) as f32 / seg as f32);
        let am = 0.5 * (a0 + a1);
        let (c0, s0, c1, s1) = (a0.cos(), a0.sin(), a1.cos(), a1.sin());
        let col = CONCRETE[(i / 2) % 2];
        let h = WALL_H;
        quad(&mut p, [ri * c0, 0.0, ri * s0], [ri * c0, h, ri * s0], [ri * c1, h, ri * s1], [ri * c1, 0.0, ri * s1], [-am.cos(), 0.0, -am.sin()], col);
        quad(&mut p, [ri * c0, h, ri * s0], [ro * c0, h, ro * s0], [ro * c1, h, ro * s1], [ri * c1, h, ri * s1], [0.0, 1.0, 0.0], CAP);
        quad(&mut p, [ro * c0, h, ro * s0], [ro * c0, 0.0, ro * s0], [ro * c1, 0.0, ro * s1], [ro * c1, h, ro * s1], [am.cos(), 0.0, am.sin()], col);
    }
    p
}

fn seg7(ch: char) -> [u8; 7] {
    match ch {
        '0' => [1, 1, 1, 1, 1, 1, 0], '1' => [0, 1, 1, 0, 0, 0, 0], '2' => [1, 1, 0, 1, 1, 0, 1], '3' => [1, 1, 1, 1, 0, 0, 1], '4' => [0, 1, 1, 0, 0, 1, 1],
        '5' => [1, 0, 1, 1, 0, 1, 1], '6' => [1, 0, 1, 1, 1, 1, 1], '7' => [1, 1, 1, 0, 0, 0, 0], '8' => [1; 7], '9' => [1, 1, 1, 1, 0, 1, 1], _ => [0; 7],
    }
}
const FSEG: [[f32; 4]; 7] = [[0.13, 0.49, 0.87, 1.0], [0.49, 0.62, 0.5, 0.87], [0.49, 0.62, 0.13, 0.5], [0.13, 0.49, 0.0, 0.13], [0.0, 0.13, 0.13, 0.5], [0.0, 0.13, 0.5, 0.87], [0.13, 0.49, 0.435, 0.565]];

fn push(p: &mut Part, x: f32, y: f32, z: f32, c: [f32; 3]) {
    p.pos.push([x, y, z]); p.nrm.push([0.0, 1.0, 0.0]); p.uv.push([0.0, 0.0]); p.col.push(c);
}

fn flabel(p: &mut Part, n: i32, cx: f32, cz: f32, s: f32, c: [f32; 3]) {
    let r = (cx * cx + cz * cz).sqrt(); let (rx, rz) = (cx / r, cz / r); let (tx, tz) = (-rz, rx);
    let wpt = |uu: f32, vv: f32| (cx + uu * s * tx + vv * s * rx, cz + uu * s * tz + vv * s * rz);
    let ds = n.to_string(); let adv = 0.78f32; let total = (ds.len() as f32 - 1.0) * adv + 0.62; let mut u0 = -total / 2.0;
    for ch in ds.chars() {
        let lit = seg7(ch);
        for k in 0..7 {
            if lit[k] != 1 { continue; }
            let [a0, a1, b0, b1] = FSEG[k];
            let (p00, p10, p11, p01) = (wpt(u0 + a0, b0), wpt(u0 + a1, b0), wpt(u0 + a1, b1), wpt(u0 + a0, b1));
            for q in [p00, p10, p11, p00, p11, p01] { push(p, q.0, 0.04, q.1, c); }
        }
        u0 += adv;
    }
}

fn cone(p: &mut Part, cx: f32, cz: f32, h: f32, rad: f32, c: [f32; 3], outward: bool) {
    let n = 6;
    for i in 0..n {
        let (a0, a1) = (2.0 * std::f32::consts::PI * i as f32 / n as f32, 2.0 * std::f32::consts::PI * (i + 1) as f32 / n as f32);
        let (a0, a1) = if outward { (a1, a0) } else { (a0, a1) };
        push(p, cx + rad * a0.cos(), 0.0, cz + rad * a0.sin(), c);
        push(p, cx + rad * a1.cos(), 0.0, cz + rad * a1.sin(), c);
        push(p, cx, h, cz, c);
    }
}

pub fn parts() -> Vec<Part> { parts_with(wall_on()) }
pub fn parts_with(with_wall: bool) -> Vec<Part> {
    let mut out = Vec::new();
    let mut g = Part::default();
    let s = HALF;
    for (ax, az, bx, bz, cx, cz) in [(-s, -s, s, -s, s, s), (-s, -s, s, s, -s, s)] {
        push(&mut g, ax, 0.0, az, ASPHALT); push(&mut g, cx, 0.0, cz, ASPHALT); push(&mut g, bx, 0.0, bz, ASPHALT);
    }
    out.push(g);
    let mut labels = Part::default();
    for d in (10..=200).step_by(10) {
        let r = d as f32 / 2.0; let w = if d % 50 == 0 { 0.30f32 } else { 0.16 }; let y = 0.02f32;
        let col = if d % 50 == 0 { YELLOW } else { WHITE };
        let seg = 72usize.max((r as f64 * 3.5).round_ties_even() as usize);
        let mut ring = Part::default();
        for i in 0..seg {
            let a0 = 2.0 * std::f32::consts::PI * i as f32 / seg as f32; let a1 = 2.0 * std::f32::consts::PI * (i + 1) as f32 / seg as f32;
            let (xi0, zi0, xo0, zo0) = ((r - w) * a0.cos(), (r - w) * a0.sin(), (r + w) * a0.cos(), (r + w) * a0.sin());
            let (xi1, zi1, xo1, zo1) = ((r - w) * a1.cos(), (r - w) * a1.sin(), (r + w) * a1.cos(), (r + w) * a1.sin());
            push(&mut ring, xi0, y, zi0, col); push(&mut ring, xo1, y, zo1, col); push(&mut ring, xo0, y, zo0, col);
            push(&mut ring, xi0, y, zi0, col); push(&mut ring, xi1, y, zi1, col); push(&mut ring, xo1, y, zo1, col);
        }
        out.push(ring);
        if d % 50 == 0 {
            let ls = (d as f32 * 0.06).clamp(2.0, 5.0);
            for (cx, cz) in [(0.0, r), (0.0, -r), (r, 0.0), (-r, 0.0)] { flabel(&mut labels, d, cx, cz, ls, LABEL); }
        }
    }
    out.push(labels);
    let mut cones = Part::default();
    if with_wall {
        for (sx, sz) in [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)] { cone(&mut cones, sx * PIT_HALF.0, sz * PIT_HALF.1, PIT_CONE_H, PIT_CONE_R, PIT_CONE, true); }
    } else {
        for k in 0..6 { let ang = k as f32 * std::f32::consts::PI / 3.0; cone(&mut cones, 2.6 * ang.cos(), 2.6 * ang.sin(), 0.62, 0.22, CONE, false); }
        cone(&mut cones, 0.0, 0.0, 0.7, 0.26, CONE, false);
    }
    out.push(cones);
    if with_wall { out.push(wall()); }
    out
}

pub fn scene(data_root: &Path) -> Result<TrackScene, String> {
    let tracks = data_root.join("tracks");
    let folder = Folder::open(&tracks.join("nurburg")).or_else(|e| { eprintln!("racer_view: skidpad horizon (nurburg) unavailable ({e}): clear sky"); Folder::open(&tracks) })?;
    let main = parts();
    let ntri: usize = main.iter().map(|p| p.pos.len() / 3).sum();
    let stats = format!("track skidpad: flat pad + 20 measurement circles, diameters 10-200 m{}; {ntri} triangles in {} parts", if main.len() > 23 { format!(", the wall at {WALL_R} m (FIX R-9)") } else { String::new() }, main.len());
    Ok(TrackScene { folder, main, road: Vec::new(), sec: Vec::new(), objects: Vec::new(), sprites: Vec::new(), stats, lap: None, sprite_sets: Vec::new(), bandtag: None })
}

