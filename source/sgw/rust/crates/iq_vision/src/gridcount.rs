// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::geom::{warp, Homography, Pt};
use crate::image::Gray;

pub const CANDIDATES: [usize; 8] = [5, 7, 9, 11, 13, 15, 17, 19];

pub const SURE: f64 = 0.35;

const BANDS: usize = 16;

pub const SHIFT: f64 = 0.03;
pub const STRETCH: f64 = 0.04;

#[derive(Clone, Debug, PartialEq)]
pub struct LineCount {
    pub across: usize,
    pub down: usize,
    pub confidence: f64,
    pub scores: Vec<(usize, f64, f64)>,
}

impl LineCount {
    pub fn lines(&self) -> Option<usize> {
        (self.across == self.down && self.confidence >= SURE).then_some(self.across)
    }

    pub fn words(&self) -> String {
        match self.lines() {
            Some(n) => format!("The camera counts {n} lines each way: a {n} x {n} board."),
            None if self.across != self.down && self.confidence >= SURE => format!(
                "The camera counts {} lines one way and {} the other: it could not count the lines.",
                self.across, self.down
            ),
            None => "The camera could not count the lines.".to_string(),
        }
    }
}

struct Straight {
    img: Gray,
    side: usize,
    margin: usize,
    reach: usize,
}

fn straighten(g: &Gray, corners: &[Pt; 4]) -> Option<Straight> {
    let edge = (0..4).map(|i| corners[i].dist(corners[(i + 1) % 4])).fold(0.0, f64::max);
    if !edge.is_finite() || edge < 8.0 {
        return None;
    }
    let side = edge.round().clamp(96.0, 760.0) as usize;
    let reach = ((side as f64 / 110.0).round() as usize).clamp(2, 7);
    let margin = side / 16 + reach + 2;
    let (a, b) = (margin as f64, (margin + side) as f64);
    let square = [Pt::new(a, a), Pt::new(b, a), Pt::new(b, b), Pt::new(a, b)];
    let to_picture = Homography::from_points(&square, corners)?;
    let full = side + 2 * margin;
    Some(Straight { img: warp(g, &to_picture, full, full), side, margin, reach })
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    if v.is_empty() {
        return 0.0;
    }
    v[v.len() / 2]
}

fn quantile(mut v: Vec<f64>, q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    if v.is_empty() {
        return 0.0;
    }
    v[((v.len() - 1) as f64 * q).round() as usize]
}

fn profiles(s: &Straight, across: bool) -> Vec<Vec<f64>> {
    let full = s.img.width;
    let w = s.reach;
    let at = |u: usize, v: usize| if across { s.img.get(u, v) as f64 } else { s.img.get(v, u) as f64 };
    let mut bands = vec![vec![0.0f64; full]; BANDS];
    for (b, acc) in bands.iter_mut().enumerate() {
        let v0 = s.margin + b * s.side / BANDS;
        let v1 = s.margin + (b + 1) * s.side / BANDS;
        for v in v0..v1 {
            for u in w..full - w {
                let d = at(u - w, v).min(at(u + w, v)) - at(u, v);
                if d > 0.0 {
                    acc[u] += d;
                }
            }
        }
        let rows = (v1 - v0).max(1) as f64;
        acc.iter_mut().for_each(|x| *x /= rows);
    }
    bands
        .into_iter()
        .map(|raw| (0..full).map(|u| (raw[u.saturating_sub(1)] + 2.0 * raw[u] + raw[(u + 1).min(full - 1)]) / 4.0).collect())
        .collect()
}

fn score_at(peak: &[f64], base: f64, spread: f64, centre: f64, pitch: f64, n: usize) -> f64 {
    let at = |x: f64| peak[(x.round().max(0.0) as usize).min(peak.len() - 1)];
    let first = centre - 0.5 * (n - 1) as f64 * pitch;
    let lines: Vec<f64> = (0..n).map(|k| at(first + k as f64 * pitch)).collect();
    let gaps: Vec<f64> = (0..n - 1).map(|k| at(first + (k as f64 + 0.5) * pitch)).collect();
    let lift = |v: f64| (v - base).max(0.0);
    let fits: Vec<f64> = (0..n)
        .map(|k| {
            let s = lift(lines[k]);
            let g = lift(if k == 0 { gaps[0] } else if k == n - 1 { gaps[n - 2] } else { gaps[k - 1].max(gaps[k]) });
            (s - g) / (s + g + 2.0 * spread)
        })
        .collect();
    quantile(fits, 0.2)
}

fn score(bands: &[Vec<f64>], side: usize, margin: usize, n: usize) -> f64 {
    let pitch = side as f64 / (n - 1) as f64;
    let reach = (0.18 * pitch).max(1.0).round() as usize;
    let centre = margin as f64 + 0.5 * side as f64;
    let shift = (SHIFT * side as f64).min(0.4 * pitch).floor() as i64;
    let steps = ((STRETCH * 0.5 * side as f64).round() as i64).max(1);
    let per_band: Vec<f64> = bands
        .iter()
        .map(|p| {
            let len = p.len();
            let peak: Vec<f64> = (0..len).map(|i| p[i.saturating_sub(reach)..=(i + reach).min(len - 1)].iter().copied().fold(f64::MIN, f64::max)).collect();
            let inside = &p[margin..=(margin + side).min(len - 1)];
            let base = median(inside.to_vec());
            let spread = 1.4826 * median(inside.iter().map(|x| (x - base).abs()).collect()) + 0.05;
            let mut best = f64::MIN;
            for k in -steps..=steps {
                let pk = pitch * (1.0 + STRETCH * k as f64 / steps as f64);
                for o in -shift..=shift {
                    best = best.max(score_at(&peak, base, spread, centre + o as f64, pk, n));
                }
            }
            best
        })
        .collect();
    median(per_band)
}

fn best(scores: &[f64]) -> (usize, f64) {
    let mut idx: Vec<usize> = (0..scores.len()).collect();
    idx.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]));
    let (b, s) = (idx[0], idx.get(1).copied());
    let margin = scores[b] - s.map_or(0.0, |s| scores[s].max(0.0));
    (b, margin.clamp(0.0, 1.0))
}

pub fn count_lines(g: &Gray, corners: &[Pt; 4]) -> LineCount {
    let none = LineCount { across: 0, down: 0, confidence: 0.0, scores: Vec::new() };
    let Some(s) = straighten(g, corners) else { return none };
    let pa = profiles(&s, true);
    let pd = profiles(&s, false);
    let sa: Vec<f64> = CANDIDATES.iter().map(|&n| score(&pa, s.side, s.margin, n)).collect();
    let sd: Vec<f64> = CANDIDATES.iter().map(|&n| score(&pd, s.side, s.margin, n)).collect();
    let (ba, ma) = best(&sa);
    let (bd, md) = best(&sd);
    LineCount {
        across: CANDIDATES[ba],
        down: CANDIDATES[bd],
        confidence: ma.min(md),
        scores: CANDIDATES.iter().enumerate().map(|(i, &n)| (n, sa[i], sd[i])).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::{effects, Item, Scene, View};

    fn board(n: usize, stones: usize, seed: u64) -> (Gray, [Pt; 4]) {
        let pitch = 22.0;
        let margin = 25.0;
        let side = (n - 1) as f64 * pitch + 2.0 * margin;
        let mut s = Scene::new(side, side);
        s.items.push(Item::GoGrid { origin: Pt::new(margin, margin), lines: n, pitch_mm: pitch });
        let mut r = crate::image::Lcg(seed);
        for i in 0..stones {
            let (c, k) = ((r.next_u32() as usize) % n, (r.next_u32() as usize) % n);
            let centre = Pt::new(margin + c as f64 * pitch + r.normal() * 0.8, margin + k as f64 * pitch + r.normal() * 0.8);
            s.items.push(Item::Stone { centre, black: i % 2 == 0, diameter_mm: 21.5 });
        }
        let v = View::tilted(640, 640, 20.0, 0.12);
        let h = v.homography(&s);
        let e = margin + (n - 1) as f64 * pitch;
        let corners = [Pt::new(margin, margin), Pt::new(e, margin), Pt::new(e, e), Pt::new(margin, e)].map(|p| h.apply(p));
        let mut img = s.render(&v, 4.0);
        effects::noise(&mut img, 4.0, seed);
        (img.to_gray(), corners)
    }

    #[test]
    fn counts_9_13_19_with_stones() {
        for n in [9, 13, 19] {
            let (g, c) = board(n, 15, n as u64);
            let got = count_lines(&g, &c);
            assert_eq!(got.lines(), Some(n), "{n}: {got:?}");
        }
    }

    #[test]
    fn a_plain_quad_is_not_sure() {
        let mut g = Gray::new(400, 400, 180);
        let mut r = crate::image::Lcg(3);
        g.data.iter_mut().for_each(|v| *v = (180.0 + r.normal() * 6.0) as u8);
        let c = [Pt::new(50.0, 50.0), Pt::new(350.0, 60.0), Pt::new(340.0, 350.0), Pt::new(60.0, 340.0)];
        let got = count_lines(&g, &c);
        assert_eq!(got.lines(), None, "{got:?}");
        assert!(got.words().contains("could not count"));
    }
}
