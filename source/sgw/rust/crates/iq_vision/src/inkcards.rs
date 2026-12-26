// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::calib::Calibration;
use crate::cards::FoundCard;
use crate::geom::Pt;
use crate::image::{Gray, Rgb};
use crate::quad::hull;
use std::sync::OnceLock;

pub const INK_RATIO: f64 = 0.72;
pub const LIGHT_SURFACE: f64 = 140.0;

#[derive(Clone, Debug)]
pub struct Blob {
    pub px: Vec<(u32, u32)>,
    pub x0: u32,
    pub y0: u32,
    pub x1: u32,
    pub y1: u32,
}

impl Blob {
    pub fn centre(&self) -> Pt {
        let n = self.px.len().max(1) as f64;
        Pt::new(self.px.iter().map(|p| p.0 as f64).sum::<f64>() / n, self.px.iter().map(|p| p.1 as f64).sum::<f64>() / n)
    }
    fn gap(&self, o: &Blob) -> f64 {
        let dx = (self.x0 as f64 - o.x1 as f64).max(o.x0 as f64 - self.x1 as f64).max(0.0);
        let dy = (self.y0 as f64 - o.y1 as f64).max(o.y0 as f64 - self.y1 as f64).max(0.0);
        (dx * dx + dy * dy).sqrt()
    }
}

pub fn label(mask: &[bool], w: usize, h: usize, min_px: usize, ox: u32, oy: u32) -> Vec<Blob> {
    let mut parent: Vec<u32> = vec![];
    let mut lab = vec![u32::MAX; w * h];
    fn find(p: &mut [u32], mut a: u32) -> u32 {
        while p[a as usize] != a {
            p[a as usize] = p[p[a as usize] as usize];
            a = p[a as usize];
        }
        a
    }
    for y in 0..h {
        for x in 0..w {
            if !mask[y * w + x] {
                continue;
            }
            let mut mine = u32::MAX;
            let near = [(-1i64, 0i64), (-1, -1), (0, -1), (1, -1)];
            for (dx, dy) in near {
                let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                if nx < 0 || ny < 0 || nx >= w as i64 {
                    continue;
                }
                let l = lab[ny as usize * w + nx as usize];
                if l == u32::MAX {
                    continue;
                }
                if mine == u32::MAX {
                    mine = find(&mut parent, l);
                } else {
                    let (a, b) = (find(&mut parent, mine), find(&mut parent, l));
                    if a != b {
                        parent[a.max(b) as usize] = a.min(b);
                        mine = a.min(b);
                    }
                }
            }
            if mine == u32::MAX {
                mine = parent.len() as u32;
                parent.push(mine);
            }
            lab[y * w + x] = mine;
        }
    }
    let mut index = vec![u32::MAX; parent.len()];
    let mut out: Vec<Blob> = vec![];
    for y in 0..h {
        for x in 0..w {
            let l = lab[y * w + x];
            if l == u32::MAX {
                continue;
            }
            let r = find(&mut parent, l) as usize;
            if index[r] == u32::MAX {
                index[r] = out.len() as u32;
                out.push(Blob { px: vec![], x0: u32::MAX, y0: u32::MAX, x1: 0, y1: 0 });
            }
            let b = &mut out[index[r] as usize];
            let (px, py) = (x as u32 + ox, y as u32 + oy);
            b.px.push((px, py));
            b.x0 = b.x0.min(px);
            b.y0 = b.y0.min(py);
            b.x1 = b.x1.max(px);
            b.y1 = b.y1.max(py);
        }
    }
    out.retain(|b| b.px.len() >= min_px);
    out
}

fn paper_level(g: &Gray, roi: (usize, usize, usize, usize), block: usize) -> Vec<f32> {
    let (x0, y0, x1, y1) = roi;
    let (w, h) = (x1 - x0, y1 - y0);
    let (gw, gh) = (w.div_ceil(block).max(1), h.div_ceil(block).max(1));
    let mut lv = vec![0f32; gw * gh];
    let mut vals = Vec::with_capacity(block * block);
    for by in 0..gh {
        for bx in 0..gw {
            vals.clear();
            for y in y0 + by * block..(y0 + (by + 1) * block).min(y1) {
                for x in x0 + bx * block..(x0 + (bx + 1) * block).min(x1) {
                    vals.push(g.get(x, y));
                }
            }
            vals.sort_unstable();
            lv[by * gw + bx] = vals.get(vals.len() * 85 / 100).copied().unwrap_or(0) as f32;
        }
    }
    let mut big = lv.clone();
    for by in 0..gh {
        for bx in 0..gw {
            let mut m = 0f32;
            for yy in by.saturating_sub(2)..(by + 3).min(gh) {
                for xx in bx.saturating_sub(2)..(bx + 3).min(gw) {
                    m = m.max(lv[yy * gw + xx]);
                }
            }
            big[by * gw + bx] = m;
        }
    }
    let mut out = vec![0f32; w * h];
    for y in 0..h {
        let fy = ((y as f64 + 0.5) / block as f64 - 0.5).clamp(0.0, (gh - 1) as f64);
        let (ya, ty) = (fy.floor() as usize, (fy - fy.floor()) as f32);
        let yb = (ya + 1).min(gh - 1);
        for x in 0..w {
            let fx = ((x as f64 + 0.5) / block as f64 - 0.5).clamp(0.0, (gw - 1) as f64);
            let (xa, tx) = (fx.floor() as usize, (fx - fx.floor()) as f32);
            let xb = (xa + 1).min(gw - 1);
            let top = big[ya * gw + xa] * (1.0 - tx) + big[ya * gw + xb] * tx;
            let bot = big[yb * gw + xa] * (1.0 - tx) + big[yb * gw + xb] * tx;
            out[y * w + x] = top * (1.0 - ty) + bot * ty;
        }
    }
    out
}

pub fn ink_blobs(g: &Gray, roi: (usize, usize, usize, usize), keep: &dyn Fn(usize, usize) -> bool, block: usize, min_px: usize) -> Vec<Blob> {
    let (x0, y0, x1, y1) = roi;
    if x1 <= x0 + 2 || y1 <= y0 + 2 {
        return vec![];
    }
    let (w, h) = (x1 - x0, y1 - y0);
    let paper = paper_level(g, roi, block);
    let mut mask = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let p = paper[y * w + x];
            mask[y * w + x] = p >= 90.0 && (g.get(x0 + x, y0 + y) as f32) < INK_RATIO as f32 * p && keep(x0 + x, y0 + y);
        }
    }
    label(&mask, w, h, min_px, x0 as u32, y0 as u32)
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub centre: Pt,
    pub along: Pt,
    pub long: f64,
    pub short: f64,
}

impl Rect {
    pub fn corners(&self, margin: f64) -> [Pt; 4] {
        let (hl, hs) = (self.long / 2.0 + margin, self.short / 2.0 + margin);
        let u = self.along;
        let mut v = Pt::new(-u.y, u.x);
        let at = |a: f64, b: f64, v: Pt| Pt::new(self.centre.x + u.x * a + v.x * b, self.centre.y + u.y * a + v.y * b);
        let q = |v: Pt| [at(-hl, -hs, v), at(-hl, hs, v), at(hl, hs, v), at(hl, -hs, v)];
        let c = q(v);
        let cross = (c[1].x - c[0].x) * (c[2].y - c[1].y) - (c[1].y - c[0].y) * (c[2].x - c[1].x);
        if cross < 0.0 {
            v = Pt::new(-v.x, -v.y);
        }
        q(v)
    }
    pub fn local(&self, p: Pt) -> (f64, f64) {
        let (dx, dy) = (p.x - self.centre.x, p.y - self.centre.y);
        (dx * self.along.x + dy * self.along.y, -dx * self.along.y + dy * self.along.x)
    }
}

pub fn min_rect(h: &[Pt]) -> Option<Rect> {
    if h.len() < 3 {
        return None;
    }
    let mut best: Option<(f64, Rect)> = None;
    for i in 0..h.len() {
        let (a, b) = (h[i], h[(i + 1) % h.len()]);
        let d = a.dist(b);
        if d < 1e-9 {
            continue;
        }
        let u = Pt::new((b.x - a.x) / d, (b.y - a.y) / d);
        let (mut u0, mut u1, mut v0, mut v1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for p in h {
            let (pu, pv) = (p.x * u.x + p.y * u.y, -p.x * u.y + p.y * u.x);
            u0 = u0.min(pu);
            u1 = u1.max(pu);
            v0 = v0.min(pv);
            v1 = v1.max(pv);
        }
        let area = (u1 - u0) * (v1 - v0);
        if best.as_ref().is_none_or(|b| area < b.0) {
            let (cu, cv) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
            let centre = Pt::new(cu * u.x - cv * u.y, cu * u.y + cv * u.x);
            let (lu, lv) = (u1 - u0 + 1.0, v1 - v0 + 1.0);
            let r = if lu >= lv { Rect { centre, along: u, long: lu, short: lv } } else { Rect { centre, along: Pt::new(-u.y, u.x), long: lv, short: lu } };
            best = Some((area, r));
        }
    }
    best.map(|b| b.1)
}

const INK_LONG_MM: f64 = 82.0;
const MARGIN_SHARE: f64 = 0.045;

#[derive(Clone, Debug)]
pub struct InkGroup {
    pub rect: Rect,
    pub px: Vec<(u32, u32)>,
    pub card: Option<FoundCard>,
    pub scale: f64,
}

fn px_per_mm(cal: &Calibration, mm: Pt) -> f64 {
    crate::cardzones::px_per_mm(cal, mm)
}

fn area_in_picture(cal: &Calibration, g: &Gray, grow_mm: f64) -> ([Pt; 4], (usize, usize, usize, usize)) {
    let (w, h) = (cal.width_mm, cal.height_mm);
    let q = [Pt::new(-grow_mm, -grow_mm), Pt::new(w + grow_mm, -grow_mm), Pt::new(w + grow_mm, h + grow_mm), Pt::new(-grow_mm, h + grow_mm)].map(|p| cal.picture_point(p));
    let x0 = q.iter().map(|p| p.x).fold(f64::MAX, f64::min).floor().max(0.0) as usize;
    let y0 = q.iter().map(|p| p.y).fold(f64::MAX, f64::min).floor().max(0.0) as usize;
    let x1 = (q.iter().map(|p| p.x).fold(f64::MIN, f64::max).ceil().max(0.0) as usize).min(g.width);
    let y1 = (q.iter().map(|p| p.y).fold(f64::MIN, f64::max).ceil().max(0.0) as usize).min(g.height);
    (q, (x0.min(x1), y0.min(y1), x1, y1))
}

fn inside_quad(q: &[Pt; 4], p: Pt) -> bool {
    let mut sign = 0.0f64;
    for i in 0..4 {
        let (a, b) = (q[i], q[(i + 1) % 4]);
        let cr = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        if cr != 0.0 {
            if sign != 0.0 && cr.signum() != sign {
                return false;
            }
            sign = cr.signum();
        }
    }
    true
}

pub fn surface_level(g: &Gray, cal: &Calibration) -> f64 {
    let mut v = vec![];
    let mut y = 2.5;
    while y < cal.height_mm {
        let mut x = 2.5;
        while x < cal.width_mm {
            let p = cal.picture_point(Pt::new(x, y));
            v.push(g.sample(p.x - 0.5, p.y - 0.5));
            x += 5.0;
        }
        y += 5.0;
    }
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

pub fn table_note(g: &Gray, cal: &Calibration) -> String {
    let level = surface_level(g, cal);
    if level < LIGHT_SURFACE {
        return format!("surface: dark (median grey {level:.0}): the cards are found by their edges");
    }
    let mut sizes: Vec<f64> = ink_groups(g, cal).iter().filter(|gr| gr.card.is_some()).map(|gr| gr.scale).collect();
    sizes.sort_by(f64::total_cmp);
    let mut s = format!("surface: light (median grey {level:.0}): the cards are found by their ink; {} found that way", sizes.len());
    if let Some(m) = sizes.get(sizes.len() / 2) {
        s.push_str(&format!(", {m:.1} times the size of a card in the {:.0} x {:.0} mm the calibration was given", cal.width_mm, cal.height_mm));
        if *m > 1.3 {
            s.push_str(" (the area marked is smaller than that)");
        } else if *m < 0.75 {
            s.push_str(" (the area marked is larger than that)");
        }
    }
    s
}

pub fn ink_groups(g: &Gray, cal: &Calibration) -> Vec<InkGroup> {
    if surface_level(g, cal) < LIGHT_SURFACE {
        return vec![];
    }
    let c = Pt::new(cal.width_mm / 2.0, cal.height_mm / 2.0);
    let k = px_per_mm(cal, c);
    let (q, roi) = area_in_picture(cal, g, 25.0);
    let block = ((6.0 * k).round() as usize).max(8);
    let min_px = ((0.8 * k * k).round() as usize).max(4);
    let mut blobs = ink_blobs(g, roi, &|x, y| inside_quad(&q, Pt::new(x as f64 + 0.5, y as f64 + 0.5)), block, min_px);
    if blobs.len() > 1500 {
        blobs.sort_by_key(|b| std::cmp::Reverse(b.px.len()));
        blobs.truncate(1500);
    }
    let longest = 2.8 * 88.0 * k;
    let (all, big): (Vec<usize>, Vec<usize>) = (0..blobs.len()).partition(|&i| ((blobs[i].x1 - blobs[i].x0).max(blobs[i].y1 - blobs[i].y0) as f64) < longest);
    let big_groups = || -> Vec<InkGroup> {
        big.iter()
            .filter_map(|&i| {
                let rect = min_rect(&hull(&blobs[i].px))?;
                Some(InkGroup { rect, px: blobs[i].px.clone(), card: None, scale: rect.long / (INK_LONG_MM * k) })
            })
            .collect()
    };
    let judge = |m: &[usize], hl: &[Pt]| -> Option<InkGroup> {
        let rect = card_box(&blobs, m, hl)?;
        let px: Vec<(u32, u32)> = m.iter().flat_map(|&i| blobs[i].px.iter().copied()).collect();
        let k_here = px_per_mm(cal, cal.table_point(rect.centre));
        let scale = rect.long / (INK_LONG_MM * k_here);
        let sizes: Vec<usize> = m.iter().map(|&i| blobs[i].px.len()).collect();
        let card = card_shaped(&rect, &px, &sizes, k_here, scale).then(|| FoundCard { corners: rect.corners(MARGIN_SHARE * rect.long), centre: rect.centre });
        Some(InkGroup { rect, px, card, scale })
    };
    let first: Vec<(Vec<usize>, InkGroup)> = group_blobs(&blobs, &all, 2.8 * k).into_iter().filter_map(|(m, hl)| judge(&m, &hl).map(|g| (m, g))).collect();
    let reads = |gr: &InkGroup| gr.card.as_ref().is_some_and(|c| face_makes_a_card(g, c));
    let median = |mut v: Vec<f64>| -> Option<f64> {
        v.sort_by(f64::total_cmp);
        (!v.is_empty()).then(|| v[v.len() / 2])
    };
    let mut size = median(first.iter().filter(|(_, gr)| reads(gr)).map(|(_, gr)| gr.scale).collect());
    if size.is_none() {
        for f in [2.4, 2.0, 1.7, 1.45, 1.25, 1.05, 0.9, 0.75, 0.6] {
            let found: Vec<f64> = group_blobs(&blobs, &all, 1.15 * f * k)
                .into_iter()
                .filter_map(|(m, hl)| judge(&m, &hl))
                .filter(|gr| (0.8..=1.25).contains(&(gr.scale / f)) && reads(gr))
                .map(|gr| gr.scale)
                .collect();
            if let Some(s) = median(found) {
                size = Some(s);
                break;
            }
        }
    }
    let Some(size) = size else {
        return first.into_iter().map(|(_, gr)| gr).chain(big_groups()).collect();
    };
    let fits = |gr: &InkGroup| (0.8..=1.25).contains(&(gr.scale / size));
    let mut out = vec![];
    let mut rest = vec![];
    for (m, gr) in first {
        if fits(&gr) && reads(&gr) {
            out.push(gr);
        } else {
            rest.extend(m);
        }
    }
    let mut left = vec![];
    for (m, hl) in group_blobs(&blobs, &rest, 1.15 * size * k) {
        if let Some(gr) = judge(&m, &hl) {
            if gr.card.is_some() && fits(&gr) {
                out.push(gr);
            } else {
                left.extend(m);
            }
        }
    }
    for m in symmetric_groups(&blobs, &left, INK_LONG_MM * size * k) {
        let pts: Vec<(u32, u32)> = m.iter().flat_map(|&i| hull(&blobs[i].px)).map(|p| (p.x as u32, p.y as u32)).collect();
        if let Some(mut gr) = judge(&m, &hull(&pts)) {
            if !fits(&gr) {
                gr.card = None;
            }
            out.push(gr);
        }
    }
    out.extend(big_groups());
    out
}

fn symmetric_groups(blobs: &[Blob], pool: &[usize], long: f64) -> Vec<Vec<usize>> {
    let reach = long * 1.25;
    let tol = long / 82.0 * 2.5;
    if pool.len() > 300 {
        return pool.iter().map(|&i| vec![i]).collect();
    }
    let mut votes: Vec<(Pt, usize, usize)> = vec![];
    for a in 0..pool.len() {
        for b in a + 1..pool.len() {
            let (i, j) = (pool[a], pool[b]);
            let (ni, nj) = (blobs[i].px.len() as f64, blobs[j].px.len() as f64);
            let (ci, cj) = (blobs[i].centre(), blobs[j].centre());
            if ni.max(nj) > 1.6 * ni.min(nj) || ci.dist(cj) > reach {
                continue;
            }
            votes.push((Pt::new((ci.x + cj.x) / 2.0, (ci.y + cj.y) / 2.0), i, j));
        }
    }
    let mut taken = std::collections::HashSet::new();
    let mut out = vec![];
    loop {
        let live: Vec<&(Pt, usize, usize)> = votes.iter().filter(|v| !taken.contains(&v.1) && !taken.contains(&v.2)).collect();
        let cell = |p: Pt| ((p.x / tol).floor() as i64, (p.y / tol).floor() as i64);
        let mut grid: std::collections::HashMap<(i64, i64), Vec<Pt>> = std::collections::HashMap::new();
        for v in &live {
            grid.entry(cell(v.0)).or_default().push(v.0);
        }
        let near = |p: Pt| -> usize {
            let (cx, cy) = cell(p);
            let mut n = 0;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    n += grid.get(&(cx + dx, cy + dy)).map_or(0, |v| v.iter().filter(|q| q.dist(p) <= tol).count());
                }
            }
            n
        };
        let best = live.iter().map(|v| (v.0, near(v.0))).max_by_key(|b| b.1);
        let Some((c, n)) = best else { break };
        if n < 3 {
            break;
        }
        let mut m: Vec<usize> = vec![];
        for v in live.iter().filter(|w| w.0.dist(c) <= tol) {
            for i in [v.1, v.2] {
                if !m.contains(&i) {
                    m.push(i);
                }
            }
        }
        let pts: Vec<(u32, u32)> = m.iter().flat_map(|&i| hull(&blobs[i].px)).map(|p| (p.x as u32, p.y as u32)).collect();
        if let Some(r) = min_rect(&hull(&pts)) {
            for &i in pool {
                let (a, b) = r.local(blobs[i].centre());
                if !m.contains(&i) && !taken.contains(&i) && a.abs() < r.long / 2.0 && b.abs() < r.short / 2.0 {
                    m.push(i);
                }
            }
        }
        taken.extend(m.iter().copied());
        out.push(m);
    }
    out.extend(pool.iter().filter(|i| !taken.contains(*i)).map(|&i| vec![i]));
    out
}

fn face_makes_a_card(g: &Gray, c: &FoundCard) -> bool {
    let (w, h) = (crate::cardzones::IX_W, crate::cardzones::IX_H);
    let dst = [Pt::new(0.0, 0.0), Pt::new(w as f64, 0.0), Pt::new(w as f64, h as f64), Pt::new(0.0, h as f64)];
    let m = crate::geom::Homography::from_points(&dst, &c.corners).unwrap_or(crate::geom::Homography::IDENTITY);
    let mut face = Gray::new(w, h, 0);
    for y in 0..h {
        for x in 0..w {
            let p = m.apply(Pt::new(x as f64 + 0.5, y as f64 + 0.5));
            face.set(x, y, g.sample(p.x - 0.5, p.y - 0.5).round().clamp(0.0, 255.0) as u8);
        }
    }
    let ink = face_ink(&face.to_rgb());
    ink.pips.is_some() || ink.court
}

fn off_card(r: &Rect) -> f64 {
    (r.long / r.short.max(1.0) / 1.42).ln().abs()
}

fn card_box(blobs: &[Blob], m: &[usize], hl: &[Pt]) -> Option<Rect> {
    let least = min_rect(hl)?;
    if off_card(&least) < 0.2 || m.len() < 3 || hl.len() < 3 {
        return Some(least);
    }
    let pts: Vec<(Pt, f64)> = m.iter().map(|&i| (blobs[i].centre(), (blobs[i].px.len() as f64).sqrt())).collect();
    let sigma2 = 2.0 * 2.0f64.powi(2);
    let score = |t: f64| -> f64 {
        let (c, s) = (t.cos(), t.sin());
        let mut sum = 0.0;
        for (proj_c, proj_s) in [(c, s), (-s, c)] {
            let a: Vec<f64> = pts.iter().map(|(p, _)| p.x * proj_c + p.y * proj_s).collect();
            for i in 0..a.len() {
                for j in i + 1..a.len() {
                    sum += pts[i].1 * pts[j].1 * (-(a[i] - a[j]).powi(2) / sigma2).exp();
                }
            }
        }
        sum
    };
    let box_at = |t: f64| -> Rect {
        let u = Pt::new(t.cos(), t.sin());
        let (mut u0, mut u1, mut v0, mut v1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for p in hl {
            let (pu, pv) = (p.x * u.x + p.y * u.y, -p.x * u.y + p.y * u.x);
            u0 = u0.min(pu);
            u1 = u1.max(pu);
            v0 = v0.min(pv);
            v1 = v1.max(pv);
        }
        let (cu, cv) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
        let centre = Pt::new(cu * u.x - cv * u.y, cu * u.y + cv * u.x);
        let (lu, lv) = (u1 - u0 + 1.0, v1 - v0 + 1.0);
        if lu >= lv { Rect { centre, along: u, long: lu, short: lv } } else { Rect { centre, along: Pt::new(-u.y, u.x), long: lv, short: lu } }
    };
    let best = (0..180).map(|k| (k as f64 * 0.5).to_radians()).filter(|&t| off_card(&box_at(t)) < 0.15).max_by(|a, b| score(*a).total_cmp(&score(*b)));
    Some(best.map(box_at).unwrap_or(least))
}

fn group_blobs(blobs: &[Blob], idx: &[usize], k: f64) -> Vec<(Vec<usize>, Vec<Pt>)> {
    let (max_long, max_short, reach) = (88.0 * k, 63.0 * k, 50.0 * k);
    let mut pairs: Vec<(f64, usize, usize)> = vec![];
    for a in 0..idx.len() {
        for b in a + 1..idx.len() {
            let d = blobs[idx[a]].gap(&blobs[idx[b]]);
            if d <= reach {
                pairs.push((d, a, b));
            }
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut root: Vec<usize> = (0..idx.len()).collect();
    let mut hulls: Vec<Vec<Pt>> = idx.iter().map(|&i| hull(&blobs[i].px)).collect();
    fn find(r: &mut [usize], mut a: usize) -> usize {
        while r[a] != a {
            r[a] = r[r[a]];
            a = r[a];
        }
        a
    }
    for (_, i, j) in pairs {
        let (a, b) = (find(&mut root, i), find(&mut root, j));
        if a == b {
            continue;
        }
        let pts: Vec<(u32, u32)> = hulls[a].iter().chain(hulls[b].iter()).map(|p| (p.x as u32, p.y as u32)).collect();
        let hb = hull(&pts);
        let Some(r) = min_rect(&hb) else { continue };
        if r.long <= max_long && r.short <= max_short {
            root[b] = a;
            hulls[a] = hb;
            hulls[b].clear();
        }
    }
    let mut members: Vec<Vec<usize>> = vec![vec![]; idx.len()];
    for i in 0..idx.len() {
        let r = find(&mut root, i);
        members[r].push(idx[i]);
    }
    members.into_iter().enumerate().filter(|(_, m)| !m.is_empty()).map(|(r, m)| (m, std::mem::take(&mut hulls[r]))).collect()
}

fn card_shaped(r: &Rect, px: &[(u32, u32)], sizes: &[usize], k: f64, scale: f64) -> bool {
    let aspect = r.long / r.short.max(1.0);
    let area = r.long * r.short;
    if sizes.len() < 4 || !(1.2..=1.8).contains(&aspect) || !(0.5..=2.8).contains(&scale) {
        return false;
    }
    if px.len() as f64 > 0.5 * area || sizes.iter().any(|&n| n as f64 > 0.33 * area) {
        return false;
    }
    let mut corner = [0usize; 4];
    let mut at = 0usize;
    for &n in sizes {
        let small = (n as f64) < 0.03 * area;
        for &(x, y) in &px[at..at + n] {
            let (a, b) = r.local(Pt::new(x as f64, y as f64));
            if small && a.abs() > r.long * 0.3 && b.abs() > r.short * 0.25 {
                corner[(a > 0.0) as usize * 2 + (b > 0.0) as usize] += 1;
            }
        }
        at += n;
    }
    let least = (px.len() / 200).max(6);
    let has = corner.map(|n| n >= least);
    if !((has[0] && has[3]) || (has[1] && has[2])) {
        return false;
    }
    symmetry(r, px, k) >= 0.55
}

fn symmetry(r: &Rect, px: &[(u32, u32)], k: f64) -> f64 {
    let (x0, y0) = (px.iter().map(|p| p.0).min().unwrap_or(0) as i64, px.iter().map(|p| p.1).min().unwrap_or(0) as i64);
    let (x1, y1) = (px.iter().map(|p| p.0).max().unwrap_or(0) as i64, px.iter().map(|p| p.1).max().unwrap_or(0) as i64);
    let (w, h) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
    let mut m = vec![false; w * h];
    for &(x, y) in px {
        m[(y as i64 - y0) as usize * w + (x as i64 - x0) as usize] = true;
    }
    let rad = (1.5 * k).round().max(1.0) as i64;
    let mut rows = vec![false; w * h];
    for y in 0..h {
        let mut last = i64::MIN / 2;
        for x in 0..w {
            if m[y * w + x] {
                last = x as i64;
            }
            rows[y * w + x] = x as i64 - last <= rad;
        }
        let mut next = i64::MAX / 2;
        for x in (0..w).rev() {
            if m[y * w + x] {
                next = x as i64;
            }
            rows[y * w + x] |= next - x as i64 <= rad;
        }
    }
    let mut grown = vec![false; w * h];
    for x in 0..w {
        let mut last = i64::MIN / 2;
        for y in 0..h {
            if rows[y * w + x] {
                last = y as i64;
            }
            grown[y * w + x] = y as i64 - last <= rad;
        }
        let mut next = i64::MAX / 2;
        for y in (0..h).rev() {
            if rows[y * w + x] {
                next = y as i64;
            }
            grown[y * w + x] |= next - y as i64 <= rad;
        }
    }
    let mut hit = 0usize;
    for &(x, y) in px {
        let (tx, ty) = ((2.0 * r.centre.x - x as f64).round() as i64, (2.0 * r.centre.y - y as f64).round() as i64);
        if tx >= x0 && ty >= y0 && tx <= x1 && ty <= y1 && grown[(ty - y0) as usize * w + (tx - x0) as usize] {
            hit += 1;
        }
    }
    hit as f64 / px.len().max(1) as f64
}

const TPL: usize = 20;

struct SuitShapes {
    masks: [[Vec<bool>; 2]; 4],
    aspect: [f64; 4],
    profiles: [Profile; 4],
    mirror: [f32; 4],
}

fn mirror_likeness(cells: &[bool]) -> f32 {
    let (mut inter, mut uni) = (0, 0);
    for j in 0..TPL {
        for i in 0..TPL {
            let (a, b) = (cells[j * TPL + i], cells[(TPL - 1 - j) * TPL + i]);
            inter += (a && b) as usize;
            uni += (a || b) as usize;
        }
    }
    inter as f32 / uni.max(1) as f32
}

#[derive(Clone, Debug, Default)]
struct Profile {
    rows: [f32; BANDS],
    cols: [f32; BANDS],
    fill: f32,
}

const BANDS: usize = 10;

fn profile(m: &[bool], w: usize, h: usize) -> Profile {
    let mut p = Profile::default();
    let mut on = 0usize;
    for j in 0..BANDS {
        let (y0, y1) = (j * h / BANDS, ((j + 1) * h / BANDS).max(j * h / BANDS + 1).min(h));
        let mut acc = 0.0;
        for y in y0..y1 {
            let row = &m[y * w..y * w + w];
            if let (Some(a), Some(b)) = (row.iter().position(|v| *v), row.iter().rposition(|v| *v)) {
                acc += (b - a + 1) as f32 / w as f32;
            }
        }
        p.rows[j] = acc / (y1 - y0).max(1) as f32;
        let (x0, x1) = (j * w / BANDS, ((j + 1) * w / BANDS).max(j * w / BANDS + 1).min(w));
        let mut acc = 0.0;
        for x in x0..x1 {
            let col: Vec<bool> = (0..h).map(|y| m[y * w + x]).collect();
            if let (Some(a), Some(b)) = (col.iter().position(|v| *v), col.iter().rposition(|v| *v)) {
                acc += (b - a + 1) as f32 / h as f32;
            }
        }
        p.cols[j] = acc / (x1 - x0).max(1) as f32;
    }
    for v in m {
        on += *v as usize;
    }
    p.fill = on as f32 / (w * h).max(1) as f32;
    p
}

fn profile_gap(a: &Profile, t: &Profile) -> f32 {
    let mut best = f32::MAX;
    for flip in [false, true] {
        let mut d = 0.0;
        for j in 0..BANDS {
            let tr = if flip { t.rows[BANDS - 1 - j] } else { t.rows[j] };
            d += (a.rows[j] - tr).abs() + 0.5 * (a.cols[j] - t.cols[j]).abs();
        }
        best = best.min(d / BANDS as f32 + 0.5 * (a.fill - t.fill).abs());
    }
    best
}

fn suit_shapes() -> &'static SuitShapes {
    static S: OnceLock<SuitShapes> = OnceLock::new();
    S.get_or_init(|| {
        let n = 96usize;
        let mut masks: [[Vec<bool>; 2]; 4] = Default::default();
        let mut aspect = [1.0; 4];
        let mut profiles: [Profile; 4] = Default::default();
        let mut mirror = [0f32; 4];
        for s in 0..4u8 {
            let at = |x: usize, y: usize| crate::synth::in_suit(s, (x as f64 + 0.5) / n as f64 * 2.0 - 1.0, (y as f64 + 0.5) / n as f64 * 2.0 - 1.0);
            let (mut x0, mut y0, mut x1, mut y1) = (n, n, 0, 0);
            for y in 0..n {
                for x in 0..n {
                    if at(x, y) {
                        x0 = x0.min(x);
                        y0 = y0.min(y);
                        x1 = x1.max(x);
                        y1 = y1.max(y);
                    }
                }
            }
            aspect[s as usize] = (x1 - x0 + 1) as f64 / (y1 - y0 + 1) as f64;
            let (bw, bh) = (x1 - x0 + 1, y1 - y0 + 1);
            let boxed: Vec<bool> = (0..bw * bh).map(|i| at(x0 + i % bw, y0 + i / bw)).collect();
            profiles[s as usize] = profile(&boxed, bw, bh);
            for flip in 0..2 {
                let mut m = vec![false; TPL * TPL];
                for j in 0..TPL {
                    for i in 0..TPL {
                        let x = x0 + ((i as f64 + 0.5) / TPL as f64 * (x1 - x0 + 1) as f64) as usize;
                        let jj = if flip == 1 { TPL - 1 - j } else { j };
                        let y = y0 + ((jj as f64 + 0.5) / TPL as f64 * (y1 - y0 + 1) as f64) as usize;
                        m[j * TPL + i] = at(x.min(n - 1), y.min(n - 1));
                    }
                }
                if flip == 0 {
                    mirror[s as usize] = mirror_likeness(&m);
                }
                masks[s as usize][flip] = m;
            }
        }
        SuitShapes { masks, aspect, profiles, mirror }
    })
}

fn suit_likeness(b: &Blob) -> ([f32; 4], f64) {
    let (w, h) = ((b.x1 - b.x0 + 1) as usize, (b.y1 - b.y0 + 1) as usize);
    let mut m = vec![false; w * h];
    for &(x, y) in &b.px {
        m[(y - b.y0) as usize * w + (x - b.x0) as usize] = true;
    }
    let mut cells = vec![false; TPL * TPL];
    for j in 0..TPL {
        for i in 0..TPL {
            let mut on = 0;
            for (sx, sy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75), (0.5, 0.5)] {
                let x = (((i as f64 + sx) / TPL as f64) * w as f64) as usize;
                let y = (((j as f64 + sy) / TPL as f64) * h as f64) as usize;
                on += m[y.min(h - 1) * w + x.min(w - 1)] as usize;
            }
            cells[j * TPL + i] = on >= 3;
        }
    }
    let sh = suit_shapes();
    let prof = profile(&m, w, h);
    let mirror = mirror_likeness(&cells);
    let mut out = [0f32; 4];
    for s in 0..4 {
        let mut best = 0f32;
        for t in &sh.masks[s] {
            let (mut inter, mut uni) = (0, 0);
            for (a, b) in cells.iter().zip(t) {
                inter += (*a && *b) as usize;
                uni += (*a || *b) as usize;
            }
            best = best.max(inter as f32 / uni.max(1) as f32);
        }
        let near = (1.0 - 2.5 * profile_gap(&prof, &sh.profiles[s])).clamp(0.0, 1.0);
        let same = (1.0 - 2.5 * ((mirror - sh.mirror[s]).abs() - 0.08).max(0.0)).clamp(0.0, 1.0);
        let ar = (w as f64 / h as f64 / sh.aspect[s]).ln().abs();
        out[s] = (0.375 * best + 0.375 * near + 0.25 * same) * (1.0 - (ar - 0.25).max(0.0) as f32 * 1.5).max(0.0);
    }
    (out, w as f64 / h as f64)
}

const SIGN_LIKE: f32 = 0.62;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FaceInk {
    pub signs: Vec<([f32; 4], usize)>,
    pub pips: Option<u8>,
    pub court: bool,
    pub colour: Option<[f32; 3]>,
}

pub fn face_ink(face: &Rgb) -> FaceInk {
    let (w, h) = (face.width, face.height);
    if w < 20 || h < 20 {
        return FaceInk::default();
    }
    let g = face.to_gray();
    let mut ls: Vec<u8> = g.data.clone();
    ls.sort_unstable();
    let paper = ls[ls.len() * 85 / 100] as f64;
    if paper < 60.0 {
        return FaceInk::default();
    }
    let mask: Vec<bool> = g.data.iter().map(|&v| (v as f64) < INK_RATIO * paper).collect();
    let u = w as f64 / 63.0;
    let min_px = ((1.0 * u * u) as usize).max(8);
    let edge = 1u32;
    let blobs: Vec<Blob> =
        label(&mask, w, h, min_px, 0, 0).into_iter().filter(|b| b.x0 >= edge && b.y0 >= edge && b.x1 + edge < w as u32 && b.y1 + edge < h as u32).collect();
    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);
    let mut signs: Vec<(usize, [f32; 4])> = vec![];
    let mut glyph_corners = [false; 4];
    let mut glyphs: Vec<usize> = vec![];
    let mut middle_other = 0usize;
    let (mut my0, mut my1, mut mx0, mut mx1) = (u32::MAX, 0u32, u32::MAX, 0u32);
    let min_sign = (3.0 * u * u) as usize;
    let max_sign = (0.08 * (w * h) as f64) as usize;
    for (i, b) in blobs.iter().enumerate() {
        let (like, _) = suit_likeness(b);
        let best = like.iter().copied().fold(0f32, f32::max);
        let c = b.centre();
        if best >= SIGN_LIKE && b.px.len() >= min_sign && b.px.len() <= max_sign {
            signs.push((i, like));
        } else {
            let corner = (c.x - cx).abs() > 0.2 * w as f64 && (c.y - cy).abs() > 0.25 * h as f64;
            if corner && b.px.len() as f64 >= 1.5 * u * u {
                glyph_corners[(c.y > cy) as usize * 2 + (c.x > cx) as usize] = true;
                glyphs.push(i);
            } else if (c.x - cx).abs() < 0.32 * w as f64 && (c.y - cy).abs() < 0.35 * h as f64 {
                middle_other += b.px.len();
                (my0, my1, mx0, mx1) = (my0.min(b.y0), my1.max(b.y1), mx0.min(b.x0), mx1.max(b.x1));
            }
        }
    }
    let middle_area = (0.64 * w as f64) * (0.7 * h as f64);
    let reach = my1 > my0 && mx1 > mx0 && (my1 - my0) as f64 >= 0.35 * h as f64 && (mx1 - mx0) as f64 >= 0.32 * w as f64;
    let court = reach && middle_other as f64 > 0.08 * middle_area;
    let pips = if court { None } else { count_pips(&blobs, &signs, &glyphs, glyph_corners, w as f64, h as f64, u) };
    if court {
        signs.retain(|(i, _)| {
            let c = blobs[*i].centre();
            !((c.x - cx).abs() < 0.32 * w as f64 && (c.y - cy).abs() < 0.35 * h as f64)
        });
    }
    let mut pc = [vec![], vec![], vec![]];
    for p in face.data.chunks_exact(3) {
        for k in 0..3 {
            pc[k].push(p[k]);
        }
    }
    let paper_c: Vec<f64> = pc
        .iter_mut()
        .map(|v| {
            v.sort_unstable();
            v[v.len() * 85 / 100].max(1) as f64
        })
        .collect();
    let mut acc = [0f64; 3];
    let mut n = 0usize;
    for (i, _) in &signs {
        for &(x, y) in &blobs[*i].px {
            let j = (y as usize * w + x as usize) * 3;
            for k in 0..3 {
                acc[k] += (paper_c[k] / (face.data[j + k].max(1) as f64)).ln().max(0.0);
            }
            n += 1;
        }
    }
    let len = (acc[0] * acc[0] + acc[1] * acc[1] + acc[2] * acc[2]).sqrt();
    let colour = (n >= 20 && len > 0.0).then(|| [(acc[0] / len) as f32, (acc[1] / len) as f32, (acc[2] / len) as f32]);
    FaceInk { signs: signs.iter().map(|s| (s.1, blobs[s.0].px.len())).collect(), pips, court, colour }
}

fn count_pips(blobs: &[Blob], signs: &[(usize, [f32; 4])], glyphs: &[usize], corners: [bool; 4], w: f64, h: f64, u: f64) -> Option<u8> {
    let q = corners.iter().filter(|c| **c).count();
    if q != 2 && q != 4 {
        return None;
    }
    let side = |p: Pt| p.x.min(w - p.x);
    let mut index = vec![false; signs.len()];
    for k in 0..4 {
        if !corners[k] {
            continue;
        }
        let in_corner = |p: Pt| ((p.y > h / 2.0) as usize * 2 + (p.x > w / 2.0) as usize) == k;
        let gs: Vec<&Blob> = glyphs.iter().map(|&i| &blobs[i]).filter(|b| in_corner(b.centre())).collect();
        let g_side = gs.iter().map(|b| side(b.centre())).fold(f64::MAX, f64::min);
        let g_wide = gs.iter().map(|b| (b.x1 - b.x0 + 1) as f64).fold(0.0, f64::max);
        let mut best: Option<(usize, f64)> = None;
        for (j, (i, _)) in signs.iter().enumerate() {
            let c = blobs[*i].centre();
            if !in_corner(c) || index[j] {
                continue;
            }
            let d = (side(c) - g_side).abs();
            if d <= g_wide.max(4.0 * u) && best.is_none_or(|b| side(c) < b.1) {
                best = Some((j, side(c)));
            }
        }
        let (j, _) = best?;
        index[j] = true;
    }
    let pips: Vec<&Blob> = signs.iter().zip(&index).filter(|(_, ix)| !**ix).map(|(s, _)| &blobs[s.0]).collect();
    let n = pips.len();
    if !(1..=10).contains(&n) {
        return None;
    }
    let sizes: Vec<usize> = pips.iter().map(|b| b.px.len()).collect();
    let (small, big) = (*sizes.iter().min()?, *sizes.iter().max()?);
    if n == 1 {
        let c = pips[0].centre();
        let ix_size = signs.iter().zip(&index).filter(|(_, ix)| **ix).map(|(s, _)| blobs[s.0].px.len()).max().unwrap_or(0);
        let central = (c.x - w / 2.0).abs() < 0.1 * w && (c.y - h / 2.0).abs() < 0.1 * h;
        return (central && big as f64 >= 2.5 * ix_size as f64).then_some(1);
    }
    if big as f64 > 2.2 * small as f64 {
        return None;
    }
    let centres: Vec<Pt> = signs.iter().map(|s| blobs[s.0].centre()).collect();
    let tol = 4.0 * u;
    let mut odd = vec![];
    for p in &centres {
        let t = Pt::new(w - p.x, h - p.y);
        if !centres.iter().any(|o| o.dist(t) <= tol) {
            odd.push(*p);
        }
    }
    let ok = odd.is_empty() || (n == 7 && odd.len() == 1 && (odd[0].x - w / 2.0).abs() <= tol);
    ok.then_some(n as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suit_signs_are_told_by_shape() {
        for s in 0..4u8 {
            let n = 30usize;
            let mut px = vec![];
            for y in 0..n {
                for x in 0..n {
                    let (fx, fy) = ((x as f64 + 0.5) / n as f64 * 2.0 - 1.0, (y as f64 + 0.5) / n as f64 * 2.0 - 1.0);
                    if crate::synth::in_suit(s, fx, -fy) {
                        px.push((x as u32 + 5, y as u32 + 5));
                    }
                }
            }
            let b = Blob { x0: px.iter().map(|p| p.0).min().unwrap(), y0: px.iter().map(|p| p.1).min().unwrap(), x1: px.iter().map(|p| p.0).max().unwrap(), y1: px.iter().map(|p| p.1).max().unwrap(), px };
            let (like, _) = suit_likeness(&b);
            let best = (0..4).max_by(|&a, &b| like[a].total_cmp(&like[b])).unwrap();
            assert_eq!(best, s as usize, "{like:?}");
        }
    }

    #[test]
    fn the_least_rectangle_round_a_turned_box() {
        let (c, a) = (Pt::new(100.0, 80.0), 0.4f64);
        let mut pts = vec![];
        for (u, v) in [(-40.0, -25.0), (40.0, -25.0), (40.0, 25.0), (-40.0, 25.0), (0.0, 0.0), (10.0, 20.0)] {
            pts.push(Pt::new(c.x + u * a.cos() - v * a.sin(), c.y + u * a.sin() + v * a.cos()));
        }
        let r = min_rect(&pts).unwrap();
        assert!((r.long - 81.0).abs() < 1.0 && (r.short - 51.0).abs() < 1.0, "{r:?}");
        assert!(r.centre.dist(c) < 0.5);
        let q = r.corners(0.0);
        assert!(q[0].dist(q[1]) < q[1].dist(q[2]), "a short side first");
    }
}
