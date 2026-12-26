// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::geom::{Homography, Pt};
use crate::image::{Gray, Lcg};
use crate::quad::{adaptive_mask, fit_quad, hull, split_level, regions};
use std::sync::OnceLock;

pub const CODES: usize = 64;
pub const CELLS: usize = 5;
pub const MODULES: usize = CELLS + 2;
pub const MAX_CORRECTED: u32 = 2;

const SEED: u64 = 0x5347_5720_7461_626c;

fn rot90(code: u32) -> u32 {
    let mut out = 0;
    for r in 0..CELLS {
        for c in 0..CELLS {
            if code >> ((CELLS - 1 - c) * CELLS + r) & 1 == 1 {
                out |= 1 << (r * CELLS + c);
            }
        }
    }
    out
}

fn mirror(code: u32) -> u32 {
    let mut out = 0;
    for r in 0..CELLS {
        for c in 0..CELLS {
            if code >> (r * CELLS + c) & 1 == 1 {
                out |= 1 << (r * CELLS + CELLS - 1 - c);
            }
        }
    }
    out
}

pub fn rotations(code: u32) -> [u32; 4] {
    let r1 = rot90(code);
    let r2 = rot90(r1);
    [code, r1, r2, rot90(r2)]
}

fn variants(code: u32) -> [u32; 8] {
    let r = rotations(code);
    let m = rotations(mirror(code));
    [r[0], r[1], r[2], r[3], m[0], m[1], m[2], m[3]]
}

pub struct Dictionary {
    pub codes: Vec<u32>,
    pub min_distance: u32,
}

fn search(min_d: u32, tries: usize) -> Vec<u32> {
    let mut rng = Lcg(SEED);
    let mut codes: Vec<u32> = Vec::new();
    for _ in 0..tries {
        if codes.len() == CODES {
            break;
        }
        let c = rng.next_u32() & ((1 << 25) - 1);
        let ones = c.count_ones();
        if !(9..=16).contains(&ones) {
            continue;
        }
        let r = rotations(c);
        if r[1..].iter().any(|&x| (x ^ c).count_ones() < min_d) {
            continue;
        }
        let m = mirror(c);
        if rotations(m).iter().any(|&x| (x ^ c).count_ones() < min_d) {
            continue;
        }
        if codes.iter().any(|&k| variants(k).iter().any(|&v| (v ^ c).count_ones() < min_d)) {
            continue;
        }
        codes.push(c);
    }
    codes
}

pub fn dictionary() -> &'static Dictionary {
    static D: OnceLock<Dictionary> = OnceLock::new();
    D.get_or_init(|| {
        for d in (5..=8).rev() {
            let codes = search(d, 400_000);
            if codes.len() == CODES {
                return Dictionary { codes, min_distance: d };
            }
        }
        panic!("marker dictionary search failed")
    })
}

pub fn min_distance() -> u32 {
    dictionary().min_distance
}

pub fn purpose(id: usize) -> String {
    const PIECES: [&str; 16] = [
        "king", "queen", "rook (queen side)", "rook (king side)", "bishop (queen side)", "bishop (king side)",
        "knight (queen side)", "knight (king side)", "pawn a", "pawn b", "pawn c", "pawn d", "pawn e", "pawn f",
        "pawn g", "pawn h",
    ];
    const CORNERS: [&str; 4] = ["top left", "top right", "bottom right", "bottom left"];
    match id {
        0..=3 => format!("board corner, {}", CORNERS[id]),
        4..=7 => format!("spare board corner, {}", CORNERS[id - 4]),
        8..=23 => format!("white {}", PIECES[id - 8]),
        24..=39 => format!("black {}", PIECES[id - 24]),
        40..=43 => "spare white queen".into(),
        44..=47 => "spare black queen".into(),
        48 => "spare white rook".into(),
        49 => "spare white knight".into(),
        50 => "spare black rook".into(),
        51 => "spare black knight".into(),
        62 | 63 => "print test".into(),
        _ => "reserved".into(),
    }
}

pub fn modules(id: usize) -> [[bool; MODULES]; MODULES] {
    let code = dictionary().codes[id];
    let mut m = [[true; MODULES]; MODULES];
    for r in 0..CELLS {
        for c in 0..CELLS {
            m[r + 1][c + 1] = code >> (r * CELLS + c) & 1 == 0;
        }
    }
    m
}

pub fn render(id: usize, module_px: usize) -> Gray {
    let n = MODULES + 2;
    let mut g = Gray::new(n * module_px, n * module_px, 255);
    let m = modules(id);
    for (r, row) in m.iter().enumerate() {
        for (c, &black) in row.iter().enumerate() {
            if black {
                for y in 0..module_px {
                    for x in 0..module_px {
                        g.set((c + 1) * module_px + x, (r + 1) * module_px + y, 0);
                    }
                }
            }
        }
    }
    g
}

#[derive(Clone, Debug, PartialEq)]
pub struct Detection {
    pub id: usize,
    pub corners: [Pt; 4],
    pub centre: Pt,
    pub corrected: u32,
    pub confidence: f32,
}

#[derive(Clone, Debug)]
pub struct DetectorConfig {
    pub threshold_radius: usize,
    pub threshold_offset: f64,
    pub min_side_px: usize,
    pub max_side_px: usize,
}

impl Default for DetectorConfig {
    fn default() -> Self {
        DetectorConfig { threshold_radius: 15, threshold_offset: 25.0, min_side_px: 14, max_side_px: 400 }
    }
}

fn sample_modules(g: &Gray, quad: &[Pt; 4]) -> Option<[[f64; MODULES]; MODULES]> {
    let unit = [Pt::new(0.0, 0.0), Pt::new(MODULES as f64, 0.0), Pt::new(MODULES as f64, MODULES as f64), Pt::new(0.0, MODULES as f64)];
    let h = Homography::from_points(&unit, quad)?;
    let mut out = [[0.0; MODULES]; MODULES];
    for (r, row) in out.iter_mut().enumerate() {
        for (c, v) in row.iter_mut().enumerate() {
            let mut s = 0.0;
            for j in 0..3 {
                for i in 0..3 {
                    let p = h.apply(Pt::new(c as f64 + 0.3 + 0.2 * i as f64, r as f64 + 0.3 + 0.2 * j as f64));
                    s += g.sample(p.x, p.y);
                }
            }
            *v = s / 9.0;
        }
    }
    Some(out)
}

pub fn decode_quad(g: &Gray, quad: &[Pt; 4]) -> Option<Detection> {
    let m = sample_modules(g, quad)?;
    let all: Vec<f64> = m.iter().flatten().copied().collect();
    let level = split_level(&all);
    let border: Vec<f64> = (0..MODULES)
        .flat_map(|i| [m[0][i], m[MODULES - 1][i], m[i][0], m[i][MODULES - 1]])
        .collect();
    let border_white = border.iter().filter(|&&v| v > level).count();
    if border_white > 3 {
        return None;
    }
    let mut code = 0u32;
    let (mut dark_sum, mut dark_n, mut light_sum, mut light_n) = (0.0, 0, 0.0, 0);
    for r in 0..CELLS {
        for c in 0..CELLS {
            let v = m[r + 1][c + 1];
            if v > level {
                code |= 1 << (r * CELLS + c);
                light_sum += v;
                light_n += 1;
            } else {
                dark_sum += v;
                dark_n += 1;
            }
        }
    }
    if light_n == 0 || dark_n == 0 {
        return None;
    }
    let contrast = (light_sum / light_n as f64 - dark_sum / dark_n as f64) / 255.0;
    let dict = dictionary();
    let mut best: Option<(usize, usize, u32)> = None;
    for (id, &k) in dict.codes.iter().enumerate() {
        for (t, &rk) in rotations(k).iter().enumerate() {
            let d = (rk ^ code).count_ones();
            if best.is_none_or(|b| d < b.2) {
                best = Some((id, t, d));
            }
        }
    }
    let (id, turns, d) = best?;
    if d > MAX_CORRECTED {
        return None;
    }
    let corners = [quad[turns % 4], quad[(turns + 1) % 4], quad[(turns + 2) % 4], quad[(turns + 3) % 4]];
    let centre = Pt::new(corners.iter().map(|p| p.x).sum::<f64>() / 4.0, corners.iter().map(|p| p.y).sum::<f64>() / 4.0);
    let confidence = ((1.0 - d as f64 / (MAX_CORRECTED + 1) as f64) * contrast.clamp(0.0, 1.0).sqrt() * (1.0 - border_white as f64 * 0.1)) as f32;
    Some(Detection { id, corners, centre, corrected: d, confidence })
}

pub fn detect(g: &Gray, cfg: &DetectorConfig) -> Vec<Detection> {
    let mask = adaptive_mask(g, cfg.threshold_radius, cfg.threshold_offset, true);
    let min_px = cfg.min_side_px * cfg.min_side_px / 4;
    let max_px = cfg.max_side_px * cfg.max_side_px;
    let mut found: Vec<Detection> = Vec::new();
    for r in regions(&mask, g.width, g.height, min_px, max_px) {
        let (bw, bh) = (r.max.0 - r.min.0 + 1, r.max.1 - r.min.1 + 1);
        if bw.max(bh) < cfg.min_side_px || bw.max(bh) > cfg.max_side_px * 3 / 2 {
            continue;
        }
        let h = hull(&r.boundary);
        let Some(q) = fit_quad(&h) else { continue };
        if let Some(d) = decode_quad(g, &q) {
            match found.iter_mut().find(|f| f.id == d.id) {
                Some(f) if f.confidence < d.confidence => *f = d,
                Some(_) => {}
                None => found.push(d),
            }
        }
    }
    found.sort_by_key(|d| d.id);
    found
}
