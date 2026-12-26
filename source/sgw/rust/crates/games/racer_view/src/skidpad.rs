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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_pad_has_julias_ground_circles_numbers_and_cones() {
        let p = parts_with(false);
        assert_eq!(p.len(), 1 + 20 + 1 + 1, "ground, 20 circles, the numbers, the cones");
        assert_eq!(p[0].pos.len(), 6);
        assert!(p[0].pos.iter().all(|v| v[1] == 0.0 && v[0].abs() == HALF && v[2].abs() == HALF));
        for (k, ring) in p[1..21].iter().enumerate() {
            let d = 10 * (k + 1); let r = d as f32 / 2.0; let w = if d % 50 == 0 { 0.30 } else { 0.16 };
            let rads: Vec<f32> = ring.pos.iter().map(|v| (v[0] * v[0] + v[2] * v[2]).sqrt()).collect();
            let (lo, hi) = (rads.iter().cloned().fold(f32::MAX, f32::min), rads.iter().cloned().fold(0.0, f32::max));
            assert!((lo - (r - w)).abs() < 1e-3 && (hi - (r + w)).abs() < 1e-3, "d {d}: {lo}..{hi}");
            assert!(ring.pos.iter().all(|v| v[1] == 0.02));
            assert_eq!(ring.pos.len(), 6 * 72usize.max((r as f64 * 3.5).round_ties_even() as usize));
            assert_eq!(ring.col[0], if d % 50 == 0 { YELLOW } else { WHITE });
        }
        assert_eq!(p[1 + 6].pos.len(), 6 * 122, "d 70: 122.5 segments round to the even 122, as Julia's round");
        let lit = (5 + 6) + (2 + 6 + 6) + (2 + 5 + 6) + (5 + 6 + 6);
        assert_eq!(p[21].pos.len(), 4 * lit * 6);
        assert!(p[21].pos.iter().all(|v| v[1] == 0.04));
        assert_eq!(p[22].pos.len(), 7 * 6 * 3);
        let top = p[22].pos.iter().map(|v| v[1]).fold(0.0, f32::max);
        assert_eq!(top, 0.7);
        assert!(p.iter().all(|q| q.tex.is_empty() && q.nrm.iter().all(|n| *n == [0.0, 1.0, 0.0])));
    }
    #[test]
    fn the_wall_rings_the_pad_outside_the_widest_circle_with_ground_beyond_it() {
        let p = parts_with(true);
        assert_eq!(p.len(), 24, "Julia's 23 parts, then the wall");
        assert_eq!(parts_with(false)[..].len(), 23);
        let w = &p[23];
        assert_eq!(w.pos.len(), 408 * 3 * 6);
        let rads: Vec<f32> = w.pos.iter().map(|v| (v[0] * v[0] + v[2] * v[2]).sqrt()).collect();
        let (lo, hi) = (rads.iter().cloned().fold(f32::MAX, f32::min), rads.iter().cloned().fold(0.0, f32::max));
        assert!((lo - WALL_R).abs() < 1e-3 && (hi - (WALL_R + WALL_T)).abs() < 1e-3, "{lo}..{hi}");
        assert!(WALL_R > 100.3 + 20.0, "room for a spin outside the 200 m circle");
        assert!(w.pos.iter().all(|v| v[1] == 0.0 || v[1] == WALL_H));
        assert!(HALF > WALL_R + WALL_T + 10.0);
        let n0 = w.nrm[0]; let c0 = w.pos[0];
        assert!(n0[0] * c0[0] + n0[2] * c0[2] < 0.0);
        assert_eq!(p[..22].iter().map(|q| q.pos.len()).collect::<Vec<_>>(), parts_with(false)[..22].iter().map(|q| q.pos.len()).collect::<Vec<_>>(), "the circles and numbers unchanged");
        let c = &p[22];
        assert_eq!(c.pos.len(), 4 * 6 * 3);
        assert!(c.col.iter().all(|k| *k == PIT_CONE));
        let tips: Vec<[f32; 3]> = c.pos.iter().filter(|v| v[1] == PIT_CONE_H).cloned().collect();
        let mut at: Vec<(i32, i32)> = tips.iter().map(|v| (v[0].round() as i32, v[2].round() as i32)).collect(); at.sort(); at.dedup();
        assert_eq!(at, vec![(-4, -2), (-4, 2), (4, -2), (4, 2)]);
        assert!(c.pos.iter().all(|v| v[0].abs() >= PIT_HALF.0 - PIT_CONE_R - 1e-4 && v[2].abs() >= PIT_HALF.1 - PIT_CONE_R - 1e-4), "nothing inside the box");
        for t in c.pos.chunks(3) {
            let (a, b, q) = (t[0], t[1], t[2]);
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [q[0] - a[0], q[1] - a[1], q[2] - a[2]]);
            let nrm = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let mid = [(a[0] + b[0]) / 2.0 - q[0], (a[2] + b[2]) / 2.0 - q[2]];
            assert!(nrm[0] * mid[0] + nrm[2] * mid[1] > 0.0 && nrm[1] > 0.0, "outward and up");
        }
    }
    #[test]
    fn the_wall_switch_removes_the_wall_only_when_set() {
        assert!(wall_on_with(None) && wall_on_with(Some("")) && wall_on_with(Some("0")));
        assert!(!wall_on_with(Some("1")) && !wall_on_with(Some("yes")));
    }
    #[test]
    fn the_numbers_read_upright_from_the_centre() {
        let mut p = Part::default();
        flabel(&mut p, 100, 0.0, 50.0, 3.0, LABEL);
        let zs: Vec<f32> = p.pos.iter().map(|v| v[2]).collect();
        let (lo, hi) = (zs.iter().cloned().fold(f32::MAX, f32::min), zs.iter().cloned().fold(f32::MIN, f32::max));
        assert!((lo - 50.0).abs() < 1e-4 && (hi - 53.0).abs() < 1e-4, "{lo}..{hi}");
    }
}
