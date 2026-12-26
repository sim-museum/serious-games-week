// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::geom::{area, Pt};
use crate::image::{Gray, Integral};

pub fn adaptive_mask(g: &Gray, radius: usize, offset: f64, dark: bool) -> Vec<bool> {
    let ii = Integral::new(g);
    let r = radius as i64;
    let mut m = vec![false; g.width * g.height];
    for y in 0..g.height {
        for x in 0..g.width {
            let (xi, yi) = (x as i64, y as i64);
            let mean = ii.mean(xi - r, yi - r, xi + r, yi + r);
            let v = g.get(x, y) as f64;
            m[y * g.width + x] = if dark { v < mean - offset } else { v > mean + offset };
        }
    }
    m
}

pub fn level_mask(g: &Gray, level: u8) -> Vec<bool> {
    g.data.iter().map(|&v| v > level).collect()
}

#[derive(Clone, Debug)]
pub struct Region {
    pub pixels: usize,
    pub boundary: Vec<(u32, u32)>,
    pub min: (usize, usize),
    pub max: (usize, usize),
}

pub fn regions(mask: &[bool], w: usize, h: usize, min_pixels: usize, max_pixels: usize) -> Vec<Region> {
    let mut label = vec![u32::MAX; w * h];
    let mut out = Vec::new();
    let mut stack = Vec::new();
    let mut members = Vec::new();
    for start in 0..w * h {
        if !mask[start] || label[start] != u32::MAX {
            continue;
        }
        let id = out.len() as u32 + 1;
        label[start] = id;
        stack.push(start);
        members.clear();
        while let Some(p) = stack.pop() {
            members.push(p);
            let (x, y) = ((p % w) as i64, (p / w) as i64);
            for dy in -1..=1i64 {
                for dx in -1..=1i64 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                        continue;
                    }
                    let q = ny as usize * w + nx as usize;
                    if mask[q] && label[q] == u32::MAX {
                        label[q] = id;
                        stack.push(q);
                    }
                }
            }
        }
        if members.len() < min_pixels || members.len() > max_pixels {
            out.push(None);
            continue;
        }
        let mut r = Region { pixels: members.len(), boundary: Vec::new(), min: (w, h), max: (0, 0) };
        for &p in &members {
            let (x, y) = (p % w, p / w);
            r.min = (r.min.0.min(x), r.min.1.min(y));
            r.max = (r.max.0.max(x), r.max.1.max(y));
            let edge = x == 0
                || y == 0
                || x + 1 == w
                || y + 1 == h
                || !mask[p - 1]
                || !mask[p + 1]
                || !mask[p - w]
                || !mask[p + w];
            if edge {
                r.boundary.push((x as u32, y as u32));
            }
        }
        out.push(Some(r));
    }
    out.into_iter().flatten().collect()
}

pub fn hull(points: &[(u32, u32)]) -> Vec<Pt> {
    let mut p: Vec<(i64, i64)> = points.iter().map(|&(x, y)| (x as i64, y as i64)).collect();
    p.sort();
    p.dedup();
    if p.len() < 3 {
        return p.into_iter().map(|(x, y)| Pt::new(x as f64, y as f64)).collect();
    }
    let cross = |o: (i64, i64), a: (i64, i64), b: (i64, i64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut lower: Vec<(i64, i64)> = Vec::new();
    for &q in &p {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 0 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<(i64, i64)> = Vec::new();
    for &q in p.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 0 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower.into_iter().map(|(x, y)| Pt::new(x as f64, y as f64)).collect()
}

fn line_dist(a: Pt, b: Pt, p: Pt) -> f64 {
    ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)) / a.dist(b).max(1e-9)
}

pub fn fit_quad(h: &[Pt]) -> Option<[Pt; 4]> {
    if h.len() < 4 {
        return None;
    }
    let c = Pt::new(h.iter().map(|p| p.x).sum::<f64>() / h.len() as f64, h.iter().map(|p| p.y).sum::<f64>() / h.len() as f64);
    let a = *h.iter().max_by(|p, q| p.dist(c).total_cmp(&q.dist(c)))?;
    let b = *h.iter().max_by(|p, q| p.dist(a).total_cmp(&q.dist(a)))?;
    let cpt = *h.iter().max_by(|p, q| line_dist(a, b, **p).total_cmp(&line_dist(a, b, **q)))?;
    let dpt = *h.iter().min_by(|p, q| line_dist(a, b, **p).total_cmp(&line_dist(a, b, **q)))?;
    if line_dist(a, b, cpt) <= 1.0 || line_dist(a, b, dpt) >= -1.0 {
        return None;
    }
    let mut q = [a, cpt, b, dpt];
    let s: f64 = (0..4).map(|i| q[i].x * q[(i + 1) % 4].y - q[(i + 1) % 4].x * q[i].y).sum();
    if s < 0.0 {
        q.swap(1, 3);
    }
    let qa = area(&q);
    let ha = area(h);
    if ha <= 0.0 || qa / ha < 0.9 {
        return None;
    }
    let qc = Pt::new(q.iter().map(|p| p.x).sum::<f64>() / 4.0, q.iter().map(|p| p.y).sum::<f64>() / 4.0);
    for p in q.iter_mut() {
        let d = p.dist(qc).max(1e-9);
        p.x += (p.x - qc.x) / d * 0.7;
        p.y += (p.y - qc.y) / d * 0.7;
    }
    Some(q)
}

pub fn split_level(values: &[f64]) -> f64 {
    let mut v: Vec<f64> = values.to_vec();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n < 2 {
        return v.first().copied().unwrap_or(128.0);
    }
    let total: f64 = v.iter().sum();
    let (mut best, mut level, mut sum0) = (-1.0, (v[0] + v[n - 1]) / 2.0, 0.0);
    for i in 0..n - 1 {
        sum0 += v[i];
        let (w0, w1) = ((i + 1) as f64, (n - i - 1) as f64);
        let (m0, m1) = (sum0 / w0, (total - sum0) / w1);
        let between = w0 * w1 * (m0 - m1).powi(2);
        if between > best {
            best = between;
            level = (v[i] + v[i + 1]) / 2.0;
        }
    }
    level
}
