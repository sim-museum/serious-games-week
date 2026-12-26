// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::analog::{self as an, Cell, Diff, Pt, Seen, Verdict};
use go::game::Game;
use go::sgf::{Colour, Move};
use iq_vision::calib::{Calibration, Surface};
use iq_vision::{Pt as Mm, Rgb};
use std::time::{Duration, Instant};

pub const PITCH_X: f64 = 22.0;
pub const PITCH_Y: f64 = 23.7;
pub const DISC: f64 = 0.35;

pub fn lines_of(cal: &Calibration) -> usize {
    match cal.surface {
        Surface::GoBoard { lines } => (lines as usize).max(2),
        _ => 19,
    }
}

pub fn board_region(cal: &Calibration) -> Vec<iq_vision::Pt> {
    let n = lines_of(cal);
    let (px, py) = pitch(cal, n);
    let (w, h) = (cal.width_mm, cal.height_mm);
    [Mm::new(-px, -py), Mm::new(w + px, -py), Mm::new(w + px, h + py), Mm::new(-px, h + py)].iter().map(|&m| cal.picture_point(m)).collect()
}

pub fn game_point(n: usize, t: usize) -> Pt {
    ((t % n) as i32, (n - 1 - t / n) as i32)
}

pub fn table_index(n: usize, p: Pt) -> usize {
    (n - 1 - p.1 as usize) * n + p.0 as usize
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub rgb: [f32; 3],
    pub grey: f32,
    pub spread: f32,
    pub chroma: f32,
    pub far: f32,
    pub dark: f32,
    pub burnt: f32,
    pub white: f32,
    pub lines: u8,
    pub arms: u8,
    pub ratio: f32,
    pub rel: f32,
    pub dim: f32,
    pub why: &'static str,
}

#[derive(Clone, Debug)]
pub struct Reading {
    pub cells: Vec<Cell>,
    pub looks: Vec<Look>,
    pub gain: f32,
    pub light: [f32; 3],
}

impl Reading {
    pub fn unknown(&self) -> usize {
        self.cells.iter().filter(|c| c.seen == Seen::Unknown).count()
    }
}

#[derive(Clone, Debug)]
pub struct Reader {
    pub lines: usize,
    pub board: Vec<[f32; 3]>,
    pub border: f32,
    pub border_rgb: [f32; 3],
    pub black: [f32; 2],
    pub white: [f32; 2],
    pub line_ref: Vec<Vec<f32>>,
    pub line_at: Vec<Vec<f32>>,
    pub grid: GridFit,
    pub marks: Vec<u64>,
}

fn sample(rgb: &Rgb, x: f64, y: f64) -> Option<[f32; 3]> {
    if !(x >= 0.0 && y >= 0.0 && x <= (rgb.width - 1) as f64 && y <= (rgb.height - 1) as f64) {
        return None;
    }
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(rgb.width - 1), (y0 + 1).min(rgb.height - 1));
    let (fx, fy) = ((x - x0 as f64) as f32, (y - y0 as f64) as f32);
    let px = |x: usize, y: usize, k: usize| rgb.data[(y * rgb.width + x) * 3 + k] as f32;
    Some(std::array::from_fn(|k| {
        let a = px(x0, y0, k) * (1.0 - fx) + px(x1, y0, k) * fx;
        let b = px(x0, y1, k) * (1.0 - fx) + px(x1, y1, k) * fx;
        a * (1.0 - fy) + b * fy
    }))
}

fn grey(c: [f32; 3]) -> f32 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}

fn chroma(c: [f32; 3]) -> f32 {
    c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2])
}

fn clipped(c: &[f32; 3]) -> bool {
    c[0].min(c[1]).min(c[2]) >= 248.0
}

pub fn white_score(m: [f32; 3], e: [f32; 3]) -> f32 {
    let ec = chroma(e);
    if ec < 20.0 {
        return 0.0;
    }
    let k = (0..3).min_by(|&a, &b| e[a].total_cmp(&e[b])).unwrap_or(2);
    let lost = 1.0 - chroma(m) / ec;
    let lift = (m[k] - e[k]) / (255.0 - e[k]).max(20.0);
    lost.min(lift)
}

pub const WHITE_SURE: f32 = 0.25;
pub const WHITE_FAINT: f32 = 0.18;

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn median(v: &mut [f32]) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    v[v.len() / 2]
}

fn median_rgb(v: &[[f32; 3]]) -> [f32; 3] {
    std::array::from_fn(|k| median(&mut v.iter().map(|c| c[k]).collect::<Vec<_>>()))
}

fn pitch(cal: &Calibration, n: usize) -> (f64, f64) {
    (cal.width_mm / (n - 1) as f64, cal.height_mm / (n - 1) as f64)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridFit {
    pub shift: Vec<[f32; 2]>,
    pub found: usize,
    pub of: usize,
    pub farthest: f32,
}

impl GridFit {
    fn at(&self, t: usize) -> (f64, f64) {
        self.shift.get(t).map_or((0.0, 0.0), |s| (s[0] as f64, s[1] as f64))
    }

    pub fn largest(&self) -> f32 {
        self.shift.iter().map(|s| s[0].hypot(s[1])).fold(0.0, f32::max)
    }

    pub fn words(&self) -> String {
        if self.shift.is_empty() && self.found * 2 >= self.of {
            format!(
                "grid: the lines were found at {} of {} points, all within {ARM_REACH} mm of the calibration's grid (up to {:.1} mm): the calibration's grid is used",
                self.found, self.of, self.farthest
            )
        } else if self.shift.is_empty() {
            format!("grid: the lines were found at {} of {} points, too few to move the points: the calibration's grid is used", self.found, self.of)
        } else {
            let mut d: Vec<f32> = self.shift.iter().map(|s| s[0].hypot(s[1])).collect();
            format!(
                "grid: the lines were found at {} of {} points; the points lie {:.1} mm (median) and up to {:.1} mm from the calibration's grid",
                self.found,
                self.of,
                median(&mut d),
                self.largest()
            )
        }
    }
}

pub const ARM_REACH: f64 = 2.5;

pub const GRID_LINE_MIN: f32 = 5.0;

fn find_line(rgb: &Rgb, cal: &Calibration, cx: f64, cy: f64, p_across: f64, p_along: f64, down: bool) -> Option<(f64, f32, f32)> {
    const STEPS: i32 = 80;
    let step = p_across / STEPS as f64;
    let w = (0.12 * STEPS as f64).round() as i32;
    let reach = (0.45 * STEPS as f64).round() as i32;
    let along: Vec<f64> = (-4..=4).map(|k| k as f64 * 0.1 * p_along).collect();
    let v: Vec<Option<f32>> = (-(reach + w)..=(reach + w))
        .map(|i| {
            let s = i as f64 * step;
            let mut sum = 0.0f32;
            let mut got = 0;
            for &a in &along {
                let m = if down { Mm::new(cx + s, cy + a) } else { Mm::new(cx + a, cy + s) };
                let p = cal.picture_point(m);
                if let Some(c) = sample(rgb, p.x, p.y) {
                    sum += grey(c);
                    got += 1;
                }
            }
            (got >= 5).then(|| sum / got as f32)
        })
        .collect();
    let at = |i: i32| v[(i + reach + w) as usize];
    let resp: Vec<(i32, f32)> = (-reach..=reach)
        .filter_map(|i| Some((i, at(i - w)?.min(at(i + w)?) - at(i)?)))
        .collect();
    if resp.len() < reach as usize {
        return None;
    }
    let &(bi, best) = resp.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
    let r = |i: i32| resp.iter().find(|x| x.0 == i).map(|x| x.1);
    let frac = match (r(bi - 1), r(bi + 1)) {
        (Some(a), Some(c)) if a + c - 2.0 * best < 0.0 => (0.5 * (a - c) / (a + c - 2.0 * best)).clamp(-0.5, 0.5),
        _ => 0.0,
    };
    let mut typical: Vec<f32> = resp.iter().map(|x| x.1.abs()).collect();
    Some(((bi as f32 + frac) as f64 * step, best, median(&mut typical)))
}

pub fn fit_grid(rgb: &Rgb, cal: &Calibration) -> GridFit {
    let n = lines_of(cal);
    let (px, py) = pitch(cal, n);
    let raw: Vec<(Option<f64>, Option<f64>)> = (0..n * n)
        .map(|t| {
            let (cx, cy) = ((t % n) as f64 * px, (t / n) as f64 * py);
            let ok = |f: Option<(f64, f32, f32)>| f.and_then(|(o, c, typ)| (c >= GRID_LINE_MIN && c >= 3.0 * typ).then_some(o));
            (ok(find_line(rgb, cal, cx, cy, px, py, true)), ok(find_line(rgb, cal, cx, cy, py, px, false)))
        })
        .collect();
    let found = raw.iter().filter(|r| r.0.is_some() && r.1.is_some()).count();
    let none = GridFit { shift: Vec::new(), found, of: n * n, farthest: 0.0 };
    if found * 2 < n * n {
        return none;
    }
    let along = |t: usize, k: usize| -> Vec<f64> {
        let (c, r) = ((t % n) as i64, (t / n) as i64);
        (-2..=2i64)
            .filter_map(|d| {
                let (cc, rr) = if k == 0 { (c, r + d) } else { (c + d, r) };
                if cc < 0 || rr < 0 || cc >= n as i64 || rr >= n as i64 {
                    return None;
                }
                let x = raw[(rr as usize) * n + cc as usize];
                if k == 0 { x.0 } else { x.1 }
            })
            .collect()
    };
    let mut shift = vec![[f32::NAN; 2]; n * n];
    for t in 0..n * n {
        for k in 0..2 {
            let mut v = along(t, k);
            if v.len() >= 2 {
                v.sort_by(f64::total_cmp);
                let m = v.len();
                shift[t][k] = if m % 2 == 1 { v[m / 2] } else { 0.5 * (v[m / 2 - 1] + v[m / 2]) } as f32;
            }
        }
    }
    for _ in 0..n {
        let before = shift.clone();
        let mut left = false;
        for t in 0..n * n {
            for k in 0..2 {
                if !before[t][k].is_nan() {
                    continue;
                }
                let (c, r) = (t % n, t / n);
                let mut v: Vec<f32> = [(c.wrapping_sub(1), r), (c + 1, r), (c, r.wrapping_sub(1)), (c, r + 1)]
                    .iter()
                    .filter(|&&(cc, rr)| cc < n && rr < n)
                    .map(|&(cc, rr)| before[rr * n + cc][k])
                    .filter(|x| !x.is_nan())
                    .collect();
                if v.is_empty() {
                    left = true;
                } else {
                    shift[t][k] = median(&mut v);
                }
            }
        }
        if !left {
            break;
        }
    }
    for s in shift.iter_mut() {
        for x in s.iter_mut() {
            if x.is_nan() {
                *x = 0.0;
            }
        }
    }
    let farthest = shift.iter().map(|s| s[0].hypot(s[1])).fold(0.0, f32::max);
    if shift.iter().all(|s| s[0].abs().max(s[1].abs()) <= ARM_REACH as f32) {
        return GridFit { shift: Vec::new(), found, of: n * n, farthest };
    }
    GridFit { shift, found, of: n * n, farthest }
}

fn point_mm(cal: &Calibration, grid: &GridFit, n: usize, t: usize) -> (f64, f64) {
    let (px, py) = pitch(cal, n);
    let (sx, sy) = grid.at(t);
    ((t % n) as f64 * px + sx, (t / n) as f64 * py + sy)
}

const DISC_SAMPLES: usize = 36;

fn disc_at(rgb: &Rgb, cal: &Calibration, grid: &GridFit, n: usize, t: usize) -> Vec<Option<[f32; 3]>> {
    let (px, py) = pitch(cal, n);
    let (cx, cy) = point_mm(cal, grid, n, t);
    let r = DISC * px.min(py);
    let mut v = Vec::with_capacity(DISC_SAMPLES);
    for q in 0..4 {
        for a in [25.0f64, 45.0, 65.0] {
            let ang = (a + 90.0 * q as f64).to_radians();
            for f in [0.4, 0.7, 1.0] {
                let p = cal.picture_point(Mm::new(cx + f * r * ang.cos(), cy + f * r * ang.sin()));
                v.push(sample(rgb, p.x, p.y));
            }
        }
    }
    v
}

fn disc(rgb: &Rgb, cal: &Calibration, grid: &GridFit, n: usize, t: usize) -> Vec<[f32; 3]> {
    disc_at(rgb, cal, grid, n, t).into_iter().flatten().collect()
}

fn outer_disc(rgb: &Rgb, cal: &Calibration, grid: &GridFit, n: usize, t: usize) -> Vec<[f32; 3]> {
    disc_at(rgb, cal, grid, n, t).into_iter().enumerate().filter(|(i, _)| i % 3 != 0).filter_map(|(_, c)| c).collect()
}

fn arm_contrasts(rgb: &Rgb, cal: &Calibration, grid: &GridFit, n: usize, t: usize) -> Vec<f32> {
    arm_profiles(rgb, cal, grid, n, t, None).into_iter().map(|(c, _)| c).collect()
}

fn arm_profiles(rgb: &Rgb, cal: &Calibration, grid: &GridFit, n: usize, t: usize, at_offsets: Option<&[f32]>) -> Vec<(f32, f32)> {
    let (px, py) = pitch(cal, n);
    let (c, r) = (t % n, t / n);
    let (cx, cy) = point_mm(cal, grid, n, t);
    let mut out = Vec::new();
    for (dx, dy, ok) in [(1.0f64, 0.0f64, c + 1 < n), (-1.0, 0.0, c > 0), (0.0, 1.0, r + 1 < n), (0.0, -1.0, r > 0)] {
        if !ok {
            continue;
        }
        let d = 0.25 * if dx != 0.0 { px } else { py };
        let at = |s: f64| {
            let p = cal.picture_point(Mm::new(cx + dx * d + dy.abs() * s, cy + dy * d + dx.abs() * s));
            sample(rgb, p.x, p.y).map(grey)
        };
        let o0 = cal.picture_point(Mm::new(cx + dx * d, cy + dy * d));
        let o1 = cal.picture_point(Mm::new(cx + dx * d + dy.abs(), cy + dy * d + dx.abs()));
        let step = (0.5 / o0.dist(o1).max(1e-3)).min(0.5);
        let span = |c: f64, r: f64| -> Vec<f64> {
            let k = (r / step).round() as i64;
            (-k..=k).map(|i| c + i as f64 * step).collect()
        };
        let places: Vec<f64> = match at_offsets.and_then(|o| o.get(out.len())) {
            Some(&o) => span(o as f64, 0.5),
            None => span(0.0, ARM_REACH),
        };
        let (on, at_s) = places.iter().filter_map(|&s| at(s).map(|g| (g, s))).fold((f32::MAX, 0.0), |a, b| if b.0 < a.0 { b } else { a });
        let mut off: Vec<f32> = [-4.6, -4.0, 4.0, 4.6].iter().filter_map(|&s| at(s)).collect();
        out.push(if on == f32::MAX || off.is_empty() { (0.0, 0.0) } else { (median(&mut off) - on, at_s as f32) });
    }
    out
}

fn arms(rgb: &Rgb, cal: &Calibration, grid: &GridFit, n: usize, t: usize, limit: f32) -> (u8, u8, f32) {
    let mut cs = arm_contrasts(rgb, cal, grid, n, t);
    let seen = cs.iter().filter(|&&c| c >= limit).count() as u8;
    let there = cs.len() as u8;
    (seen, there, median(&mut cs))
}

pub const LINE_SEEN: f32 = 10.0;

fn border_grey(rgb: &Rgb, cal: &Calibration, grid: &GridFit, n: usize) -> f32 {
    grey(border_rgb(rgb, cal, grid, n))
}

fn border_rgb(rgb: &Rgb, cal: &Calibration, grid: &GridFit, n: usize) -> [f32; 3] {
    let (px, py) = pitch(cal, n);
    let (w, h) = (cal.width_mm, cal.height_mm);
    let mut v = Vec::new();
    for k in 0..n {
        let (x, y) = ((k as f64 + 0.5).min((n - 1) as f64) * px, (k as f64 + 0.5).min((n - 1) as f64) * py);
        let s = |t: usize| grid.at(t);
        let (top, bottom, left, right) = (s(k), s((n - 1) * n + k), s(k * n), s(k * n + n - 1));
        for (m, d) in [
            (Mm::new(x, -0.5 * py), top),
            (Mm::new(x, h + 0.5 * py), bottom),
            (Mm::new(-0.5 * px, y), left),
            (Mm::new(w + 0.5 * px, y), right),
        ] {
            let p = cal.picture_point(Mm::new(m.x + d.0, m.y + d.1));
            if let Some(c) = sample(rgb, p.x, p.y) {
                v.push(c);
            }
        }
    }
    if v.is_empty() {
        return [0.0; 3];
    }
    median_rgb(&v)
}

const TERMS: usize = 8;

fn terms(u: f64, v: f64, r: f64) -> [f64; TERMS] {
    let r4 = r.powi(4);
    [1.0, u, v, u * u, v * v, u * v, r4, r4 * r * r]
}

fn fit(pts: &[(f64, f64, f64, f64)], k: usize) -> Option<[f64; TERMS]> {
    let mut a = [[0.0f64; TERMS + 1]; TERMS];
    for &(u, v, r, y) in pts {
        let t = terms(u, v, r);
        for i in 0..k {
            for j in 0..k {
                a[i][j] += t[i] * t[j];
            }
            a[i][TERMS] += t[i] * y;
        }
    }
    let scale = (0..k).map(|i| a[i][i]).fold(0.0f64, f64::max).max(1e-300);
    for c in 0..k {
        let p = (c..k).max_by(|&x, &y| a[x][c].abs().total_cmp(&a[y][c].abs()))?;
        if a[p][c].abs() < 1e-9 * scale {
            return None;
        }
        a.swap(c, p);
        for r in 0..k {
            if r != c {
                let f = a[r][c] / a[c][c];
                for j in c..=TERMS {
                    a[r][j] -= f * a[c][j];
                }
            }
        }
    }
    let mut out = [0.0; TERMS];
    for i in 0..k {
        out[i] = a[i][TERMS] / a[i][i];
    }
    Some(out)
}

fn eval(c: &[f64; TERMS], u: f64, v: f64, r: f64) -> f64 {
    terms(u, v, r).iter().zip(c).map(|(t, c)| t * c).sum()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointLook {
    pub point: Pt,
    pub samples: usize,
    pub rgb: [f32; 3],
    pub grey: f32,
    pub chroma: f32,
    pub paper: [f32; 3],
    pub rel: f32,
    pub chroma_rel: f32,
    pub dark: f32,
    pub far: f32,
    pub burnt: f32,
    pub lines: u8,
    pub arms: u8,
    pub line_contrast: f32,
    pub line_seen: f32,
    pub shift: [f32; 2],
    pub why: Option<&'static str>,
}

#[derive(Clone, Debug, Default)]
pub struct BoardLook {
    pub lines: usize,
    pub points: Vec<PointLook>,
    pub usable: usize,
    pub fitted: usize,
    pub grid: GridFit,
}

impl BoardLook {
    pub fn differing(&self) -> Vec<(Pt, &'static str)> {
        let mut v: Vec<(Pt, &'static str)> = self.points.iter().filter_map(|p| p.why.map(|w| (p.point, w))).collect();
        v.sort_by_key(|(p, _)| (-p.1, p.0));
        v
    }

    pub fn table(&self) -> String {
        let mut s = format!(
            "{} x {} board: {} of {} points measured, {} fit the smooth light, {} differ from the plain board\n",
            self.lines,
            self.lines,
            self.usable,
            self.points.len(),
            self.fitted,
            self.points.iter().filter(|p| p.why.is_some()).count()
        );
        s += &self.grid.words();
        s += "\n";
        s += "point samples    R     G     B  grey  chroma paper_grey   rel chroma_rel  dark   far burnt lines line_contrast shift_x shift_y why\n";
        let mut pts: Vec<&PointLook> = self.points.iter().collect();
        pts.sort_by_key(|p| (-p.point.1, p.point.0));
        for p in pts {
            s += &format!(
                "{:>5} {:>7} {:5.0} {:5.0} {:5.0} {:5.1} {:7.1} {:10.1} {:5.2} {:10.2} {:5.2} {:5.2} {:5.2} {:>3}/{} {:13.1} {:7.1} {:7.1} {}\n",
                an::point_name(p.point),
                p.samples,
                p.rgb[0],
                p.rgb[1],
                p.rgb[2],
                p.grey,
                p.chroma,
                grey(p.paper),
                p.rel,
                p.chroma_rel,
                p.dark,
                p.far,
                p.burnt,
                p.lines,
                p.arms,
                p.line_contrast,
                p.shift[0],
                p.shift[1],
                p.why.unwrap_or("-")
            );
        }
        s
    }
}

pub const FAR_SHARE: f32 = 0.15;
pub const FAR_MIN: f32 = 24.0;

fn far_tol(e: [f32; 3]) -> f32 {
    (FAR_SHARE * dist(e, [0.0; 3])).max(FAR_MIN)
}

pub fn look_board(rgb: &Rgb, cal: &Calibration) -> BoardLook {
    look_board_on(rgb, cal, fit_grid(rgb, cal))
}

pub fn look_board_on(rgb: &Rgb, cal: &Calibration, grid: GridFit) -> BoardLook {
    let n = lines_of(cal);
    let span = (n - 1).max(1) as f64;
    let uv = |t: usize| ((t % n) as f64 / span * 2.0 - 1.0, (t / n) as f64 / span * 2.0 - 1.0);
    let centre = ((rgb.width as f64 - 1.0) / 2.0, (rgb.height as f64 - 1.0) / 2.0);
    let rad: Vec<f64> = (0..n * n)
        .map(|t| {
            let (x, y) = point_mm(cal, &grid, n, t);
            let p = cal.picture_point(Mm::new(x, y));
            (p.x - centre.0).hypot(p.y - centre.1)
        })
        .collect();
    let rmax = rad.iter().copied().filter(|r| r.is_finite()).fold(1.0f64, f64::max);
    let rr = |t: usize| if rad[t].is_finite() { rad[t] / rmax } else { 1.0 };
    let arm_cs: Vec<Vec<f32>> = (0..n * n).map(|t| arm_contrasts(rgb, cal, &grid, n, t)).collect();
    let mut pts: Vec<PointLook> = (0..n * n)
        .map(|t| {
            let d = disc(rgb, cal, &grid, n, t);
            let med = median_rgb(&d);
            let (lines, arms_n, lc) = arms(rgb, cal, &grid, n, t, LINE_SEEN);
            let (sx, sy) = grid.at(t);
            PointLook {
                line_seen: LINE_SEEN,
                shift: [sx as f32, sy as f32],
                point: game_point(n, t),
                samples: d.len(),
                rgb: med,
                grey: grey(med),
                chroma: chroma(med),
                lines,
                arms: arms_n,
                line_contrast: lc,
                ..Default::default()
            }
        })
        .collect();
    let usable: Vec<usize> = (0..n * n).filter(|&t| pts[t].samples >= 12).collect();
    let mut keep = usable.clone();
    let mut coef = [[0.0f64; TERMS]; 3];
    for round in 0..4 {
        let k = if keep.len() >= 32 { TERMS } else if keep.len() >= 24 { 6 } else if keep.len() >= 6 { 3 } else { 1 };
        for ch in 0..3 {
            let data: Vec<(f64, f64, f64, f64)> = keep.iter().map(|&t| (uv(t).0, uv(t).1, rr(t), pts[t].rgb[ch] as f64)).collect();
            coef[ch] = fit(&data, k).or_else(|| fit(&data, k.min(6))).or_else(|| fit(&data, 1)).unwrap_or([0.0; TERMS]);
        }
        if round == 3 {
            break;
        }
        let res = |t: usize| {
            let (u, v) = uv(t);
            let e: [f32; 3] = std::array::from_fn(|ch| eval(&coef[ch], u, v, rr(t)) as f32);
            (pts[t].grey - grey(e)).abs().max(dist(pts[t].rgb, e) * 0.5)
        };
        let mut r: Vec<f32> = keep.iter().map(|&t| res(t)).collect();
        let mad = median(&mut r) * 1.4826;
        let lim = (3.0 * mad).max(8.0);
        let next: Vec<usize> = usable.iter().copied().filter(|&t| res(t) <= lim).collect();
        if next.len() < 3 || next == keep {
            break;
        }
        keep = next;
    }
    let typical = median(&mut usable.iter().map(|&t| {
        let (u, v) = uv(t);
        grey(std::array::from_fn(|ch| eval(&coef[ch], u, v, rr(t)) as f32))
    }).collect::<Vec<f32>>()).max(1.0);
    for &t in &usable {
        let (u, v) = uv(t);
        let e: [f32; 3] = std::array::from_fn(|ch| (eval(&coef[ch], u, v, rr(t)) as f32).clamp(1.0, 255.0));
        let seen = LINE_SEEN * (grey(e) / typical).clamp(0.5, 1.0);
        pts[t].line_seen = seen;
        pts[t].lines = arm_cs[t].iter().filter(|&&c| c >= seen).count() as u8;
        let d = disc(rgb, cal, &grid, n, t);
        let nn = d.len() as f32;
        let o = outer_disc(rgb, cal, &grid, n, t);
        let no = o.len().max(1) as f32;
        let (eg, ec) = (grey(e).max(1.0), chroma(e).max(1.0));
        let p = &mut pts[t];
        p.paper = e;
        p.rel = p.grey / eg;
        p.chroma_rel = p.chroma / ec;
        p.dark = o.iter().filter(|c| grey(**c) < 0.6 * eg).count() as f32 / no;
        p.far = o
            .iter()
            .filter(|c| {
                let k = grey(**c) / eg;
                let lit: [f32; 3] = std::array::from_fn(|ch| e[ch] * k);
                dist(**c, lit) > far_tol(lit)
            })
            .count() as f32
            / no;
        p.burnt = d.iter().filter(|c| clipped(c)).count() as f32 / nn;
        p.why = if p.dark > 0.3 || p.rel < 0.75 {
            Some("dark")
        } else if p.burnt > 0.5 && eg < 235.0 {
            Some("bright")
        } else if p.rel > 1.15 {
            Some("bright")
        } else if ec >= 20.0 && p.chroma_rel < 0.5 && p.far > 0.3 {
            Some("pale")
        } else if p.far > 0.5 {
            Some("colour")
        } else {
            None
        };
    }
    let with_lines = usable.iter().filter(|&&t| pts[t].lines >= 2).count();
    if with_lines * 10 >= usable.len() * 6 {
        for &t in &usable {
            if pts[t].why.is_none() && pts[t].lines == 0 {
                pts[t].why = Some("lines hidden");
            }
        }
    }
    for t in 0..n * n {
        if pts[t].samples < 12 {
            pts[t].why = Some("outside the picture");
        }
    }
    let fitted = keep.len();
    BoardLook { lines: n, usable: usable.len(), fitted, points: pts, grid }
}

pub fn top_down(rgb: &Rgb, cal: &Calibration, grid: &GridFit, px_per_mm: f64) -> Rgb {
    let n = lines_of(cal);
    let (px, py) = pitch(cal, n);
    let (w, h) = (((cal.width_mm + 2.0 * px) * px_per_mm).round() as usize, ((cal.height_mm + 2.0 * py) * px_per_mm).round() as usize);
    let mut out = Rgb { width: w, height: h, data: vec![0; w * h * 3] };
    for y in 0..h {
        for x in 0..w {
            let m = Mm::new(x as f64 / px_per_mm - px, y as f64 / px_per_mm - py);
            let p = cal.picture_point(m);
            if let Some(c) = sample(rgb, p.x, p.y) {
                let i = (y * w + x) * 3;
                for k in 0..3 {
                    out.data[i + k] = c[k].round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
    for t in 0..n * n {
        let (x, y) = point_mm(cal, grid, n, t);
        let (cx, cy) = (((x + px) * px_per_mm).round() as i64, ((y + py) * px_per_mm).round() as i64);
        for d in -2i64..=2 {
            for (xx, yy) in [(cx + d, cy), (cx, cy + d)] {
                if xx >= 0 && yy >= 0 && (xx as usize) < w && (yy as usize) < h {
                    let i = (yy as usize * w + xx as usize) * 3;
                    out.data[i..i + 3].copy_from_slice(&[255, 0, 0]);
                }
            }
        }
    }
    out
}

pub type StartError = String;

pub fn differing_words(d: &[(Pt, &'static str)]) -> String {
    let shown: Vec<String> = d.iter().take(8).map(|(p, w)| format!("{} ({w})", an::point_name(*p))).collect();
    let more = if d.len() > shown.len() { format!(" and {} more", d.len() - shown.len()) } else { String::new() };
    format!("{}{more}", shown.join(", "))
}

impl Reader {
    pub fn learn(rgb: &Rgb, cal: &Calibration, start: &[Option<Colour>]) -> Result<Reader, StartError> {
        Reader::learn_with(rgb, cal, start, false)
    }

    pub fn learn_anyway(rgb: &Rgb, cal: &Calibration, start: &[Option<Colour>]) -> Result<Reader, StartError> {
        Reader::learn_with(rgb, cal, start, true)
    }

    fn learn_with(rgb: &Rgb, cal: &Calibration, start: &[Option<Colour>], anyway: bool) -> Result<Reader, StartError> {
        let n = lines_of(cal);
        if start.len() != n * n {
            return Err(format!(
                "The board was calibrated as {n} x {n}, but the game is on a board of another size. Calibrate again with the game's board size."
            ));
        }
        let b = look_board(rgb, cal);
        if b.usable * 10 < 3 * n * n {
            return Err(format!(
                "The board is not where it was calibrated: only {} of {} points are inside the picture. Put it back under the camera as it was, or calibrate again (Back to calibrate).",
                b.usable,
                n * n
            ));
        }
        let game_index = |t: usize| {
            let p = game_point(n, t);
            p.1 as usize * n + p.0 as usize
        };
        let empty_t: Vec<usize> = (0..n * n).filter(|&t| start[game_index(t)].is_none()).collect();
        let wrong: Vec<(Pt, &'static str)> = b.differing().into_iter().filter(|(p, _)| start[p.1 as usize * n + p.0 as usize].is_none()).collect();
        if !anyway && b.fitted * 2 < b.usable {
            return Err(format!(
                "The board is not where it was calibrated: {} of {} points do not look like one plain board ({}). Put it back under the camera as it was, or calibrate again (Back to calibrate). If the board is right and empty, press Learn anyway.",
                b.usable - b.fitted,
                b.usable,
                differing_words(&wrong)
            ));
        }
        if !anyway && !wrong.is_empty() {
            return Err(format!(
                "The board is not as the game starts: there is something on {} ({} of {} points differ from the plain board). Take off the stones that do not belong there (and your hands), then press Start the game again. If the board really is as the game starts, press Learn anyway.",
                differing_words(&wrong),
                wrong.len(),
                empty_t.len()
            ));
        }
        let board: Vec<[f32; 3]> = (0..n * n)
            .map(|t| {
                let p = &b.points[t];
                if p.samples < 12 {
                    p.rgb
                } else if p.why.is_none() && start[game_index(t)].is_none() {
                    p.rgb
                } else {
                    p.paper
                }
            })
            .collect();
        let grid = b.grid.clone();
        let profiles: Vec<Vec<(f32, f32)>> = (0..n * n).map(|t| arm_profiles(rgb, cal, &grid, n, t, None)).collect();
        let line_ref: Vec<Vec<f32>> = (0..n * n)
            .map(|t| {
                let p = &b.points[t];
                let ok = p.why.is_none() && start[game_index(t)].is_none();
                profiles[t].iter().map(|&(c, _)| if ok && c >= LINE_SEEN { c } else { 0.0 }).collect()
            })
            .collect();
        let line_at: Vec<Vec<f32>> = profiles.iter().map(|v| v.iter().map(|&(_, o)| o).collect()).collect();
        let marks: Vec<u64> = (0..n * n)
            .map(|t| {
                let p = &b.points[t];
                if p.why.is_some() || start[game_index(t)].is_some() {
                    return 0;
                }
                let e = board[t];
                let (eg, tol) = (grey(e).max(1.0), far_tol(e));
                let d = disc_at(rgb, cal, &grid, n, t);
                let m = d.iter().enumerate().fold(0u64, |m, (i, c)| match c {
                    Some(c) if dist(*c, e) > tol || grey(*c) < 0.6 * eg => m | 1 << i,
                    _ => m,
                });
                if m.count_ones() as usize * 2 <= DISC_SAMPLES { m } else { 0 }
            })
            .collect();
        let mut r = Reader {
            lines: n,
            board,
            border: border_grey(rgb, cal, &grid, n).max(1.0),
            border_rgb: border_rgb(rgb, cal, &grid, n),
            black: [0.2, 0.1],
            white: [1.25, 0.1],
            line_ref,
            line_at,
            grid,
            marks,
        };
        let reading = r.read(rgb, cal);
        if !anyway {
            let missing: Vec<Pt> = (0..n * n)
                .filter(|&i| start[i].is_some() && reading.cells[i].seen != Seen::of(start[i]))
                .map(|i| ((i % n) as i32, (i / n) as i32))
                .collect();
            if !missing.is_empty() {
                return Err(format!(
                    "The handicap stones are not all on the board: put black stones on {}, then press Start the game again.",
                    an::point_list(&missing)
                ));
            }
        }
        r.learn_stones(&reading, start);
        Ok(r)
    }

    pub fn learn_stones(&mut self, r: &Reading, pos: &[Option<Colour>]) {
        let n = self.lines;
        for t in 0..n * n {
            let p = game_point(n, t);
            let i = p.1 as usize * n + p.0 as usize;
            let (Some(c), Some(want)) = (r.cells[i].seen.colour(), pos[i]) else { continue };
            if c != want || !r.cells[i].sure {
                continue;
            }
            let e: [f32; 3] = std::array::from_fn(|k| self.board[t][k] * r.light[k]);
            let f = [r.looks[t].grey / grey(e).max(1.0), r.looks[t].chroma / chroma(e).max(1.0)];
            let centre = if c == Colour::B { &mut self.black } else { &mut self.white };
            for k in 0..2 {
                centre[k] = centre[k] * 0.9 + f[k] * 0.1;
            }
        }
    }

    pub fn read(&self, rgb: &Rgb, cal: &Calibration) -> Reading {
        let n = self.lines;
        let now = border_rgb(rgb, cal, &self.grid, n);
        let gain = (grey(now) / self.border).clamp(0.2, 3.0);
        let light: [f32; 3] = std::array::from_fn(|k| {
            let then = self.border_rgb[k];
            if then < 1.0 || (then >= 250.0 && now[k] >= 250.0) { gain } else { (now[k] / then).clamp(0.8 * gain, 1.25 * gain) }
        });
        let mut cells = vec![Cell::UNKNOWN; n * n];
        let mut looks = vec![Look::default(); n * n];
        for t in 0..n * n {
            let mark = self.marks.get(t).copied().unwrap_or(0);
            let d: Vec<[f32; 3]> = disc_at(rgb, cal, &self.grid, n, t).into_iter().enumerate().filter(|(i, _)| mark & (1 << i) == 0).filter_map(|(_, c)| c).collect();
            let (look, cell) = self.classify(rgb, cal, t, &d, gain, light);
            looks[t] = look;
            let p = game_point(n, t);
            cells[p.1 as usize * n + p.0 as usize] = cell;
        }
        Reading { cells, looks, gain, light }
    }

    pub fn table(&self, rgb: &Rgb, cal: &Calibration) -> String {
        let n = self.lines;
        let r = self.read(rgb, cal);
        let mut s = format!("light against the start {:.3} (red, green, blue {:.3} {:.3} {:.3})\n", r.gain, r.light[0], r.light[1], r.light[2]);
        s += "point    R     G     B  empty_R empty_G empty_B  grey_rel chroma_rel white  far  dark burnt lines ratio read\n";
        let mut ts: Vec<usize> = (0..n * n).collect();
        ts.sort_by_key(|&t| {
            let p = game_point(n, t);
            (-p.1, p.0)
        });
        for t in ts {
            let l = r.looks[t];
            let e: [f32; 3] = std::array::from_fn(|k| (self.board[t][k] * r.light[k]).min(255.0));
            let p = game_point(n, t);
            let c = r.cells[p.1 as usize * n + p.0 as usize];
            s += &format!(
                "{:>5} {:5.0} {:5.0} {:5.0} {:8.0} {:7.0} {:7.0} {:9.2} {:10.2} {:5.2} {:4.2} {:5.2} {:5.2} {:>3}/{} {:5.2} {}\n",
                an::point_name(p),
                l.rgb[0],
                l.rgb[1],
                l.rgb[2],
                e[0],
                e[1],
                e[2],
                l.grey / grey(e).max(1.0),
                l.chroma / chroma(e).max(1.0),
                l.white,
                l.far,
                l.dark,
                l.burnt,
                l.lines,
                l.arms,
                l.ratio,
                match (c.seen, c.sure) {
                    (Seen::Unknown, _) => "cannot read".to_string(),
                    (x, true) => format!("{x:?}").to_lowercase(),
                    (x, false) => format!("{} (faint)", format!("{x:?}").to_lowercase()),
                }
            );
        }
        s
    }

    fn classify(&self, rgb: &Rgb, cal: &Calibration, t: usize, d: &[[f32; 3]], gain: f32, light: [f32; 3]) -> (Look, Cell) {
        let n = self.lines;
        if d.len() < 12 {
            return (Look::default(), Cell::UNKNOWN);
        }
        let e: [f32; 3] = std::array::from_fn(|k| (self.board[t][k] * light[k]).min(255.0));
        let (eg, ec) = (grey(e).max(1.0), chroma(e).max(1.0));
        let tol = far_tol(e);
        let nn = d.len() as f32;
        let mut greys: Vec<f32> = d.iter().map(|&c| grey(c)).collect();
        let mean = greys.iter().sum::<f32>() / nn;
        let spread = (greys.iter().map(|g| (g - mean).powi(2)).sum::<f32>() / nn).sqrt();
        let m = median(&mut greys);
        let mc = median(&mut d.iter().map(|&c| chroma(c)).collect::<Vec<_>>());
        let share = |f: &dyn Fn(&[f32; 3]) -> bool| d.iter().filter(|c| f(c)).count() as f32 / nn;
        let far = share(&|c| dist(*c, e) > tol);
        let dark = share(&|c| grey(*c) < 0.5 * eg);
        let dim = share(&|c| grey(*c) < 0.7 * eg);
        let burnt = share(&|c| clipped(c));
        let refs = self.line_ref.get(t).cloned().unwrap_or_default();
        let learned = refs.iter().filter(|&&c| c > 0.0).count();
        let now: Vec<f32> = arm_profiles(rgb, cal, &self.grid, n, t, self.line_at.get(t).map(|v| v.as_slice())).into_iter().map(|(c, _)| c).collect();
        let shown = now
            .iter()
            .enumerate()
            .filter(|&(i, &c)| {
                let r = refs.get(i).copied().unwrap_or(0.0);
                if r > 0.0 { c >= (0.4 * r * gain).max(0.6 * LINE_SEEN) } else { c >= LINE_SEEN }
            })
            .count();
        let (lines, there) = (shown as u8, now.len() as u8);
        let lines_ok = learned < 2 || shown >= 2.max(learned - 1);
        let f = [m / eg, mc / ec];
        let dc = |c: [f32; 2]| ((f[0] - c[0]).powi(2) + (f[1] - c[1]).powi(2)).sqrt();
        let mut ds = [(dc([1.0, 1.0]), Seen::Empty), (dc(self.black), Seen::Black), (dc(self.white), Seen::White)];
        ds.sort_by(|a, b| a.0.total_cmp(&b.0));
        let ratio = ds[0].0 / ds[1].0.max(1e-6);
        let nearest = ds[0].1;
        let med = median_rgb(d);
        let white = white_score(med, e);
        let hidden = lines <= 1;
        let rel = m / eg;
        let mut look = Look { rgb: med, grey: m, spread, chroma: mc, far, dark, burnt, white, lines, arms: there, ratio, rel, dim, why: "" };
        let coloured = ec >= 20.0;
        let washed = burnt > 0.5 && eg < 235.0;
        let cell = if burnt > 0.3 && !washed {
            Cell::UNKNOWN
        } else if rel < 0.5 && dark > 0.5 && (hidden || (rel < 0.45 && dark > 0.6)) && nearest == Seen::Black && ratio < 0.6 {
            Cell::sure(Seen::Black)
        } else if rel < 0.7 && dim > 0.5 {
            look.why = if rel >= 0.5 {
                "dim, not dark: the median is half the paper's grey or more"
            } else if dark <= 0.5 {
                "dim, not dark: half the disc or less is dark"
            } else if !(hidden || (rel < 0.45 && dark > 0.6)) {
                "the line cross shows through"
            } else if nearest != Seen::Black {
                "nearer the paper or a white stone than a black one"
            } else {
                "halfway between black and another colour"
            };
            Cell { seen: Seen::Black, sure: false }
        } else if coloured && white >= WHITE_SURE && rel > 0.92 && far > 0.35 && (hidden || white >= 1.2 * WHITE_SURE) {
            Cell::sure(Seen::White)
        } else if (!coloured || washed) && rel > 0.85 && far > 0.6 && (rel > 1.15 || washed) && hidden && (nearest == Seen::White || washed) && ratio < 0.6 {
            Cell::sure(Seen::White)
        } else if (coloured && white >= WHITE_FAINT && rel > 0.85) || (rel > 0.78 && far > 0.3 && ((!coloured && rel > 1.1) || washed)) {
            look.why = if !coloured || washed {
                "brighter than the paper, but not clearly a stone (no colour to judge by, or washed out)"
            } else if white < WHITE_SURE {
                "white score under the sure line"
            } else if rel <= 0.92 {
                "darker than a white stone (a shadow over it?)"
            } else if far <= 0.35 {
                "too little of the disc differs from the paper"
            } else {
                "the line cross shows through"
            };
            Cell { seen: Seen::White, sure: false }
        } else if !(coloured && white >= WHITE_FAINT) && far < 0.3 && (rel - 1.0).abs() < 0.15 && lines_ok && nearest == Seen::Empty {
            Cell::sure(Seen::Empty)
        } else {
            Cell::UNKNOWN
        };
        (look, cell)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Setup,
    Watching,
    Confirm { moves: Vec<Move>, unread: Vec<Pt>, pass: bool },
    Fix { diffs: Vec<Diff>, note: String },
    Over,
}

pub const MISMATCH_READS: u32 = 12;

pub const CONFIRM_STILL: Duration = Duration::from_millis(1500);

#[derive(Clone, Debug)]
pub struct Pending {
    pub moves: Vec<Move>,
    pub since: Instant,
    pub sure: u32,
    pub faint: u32,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub reader: Option<Reader>,
    pub need: u32,
    last: Option<Vec<Cell>>,
    last_verdict: Option<Verdict>,
    run: u32,
    pub phase: Phase,
    pub note: String,
    pub lift: Vec<Pt>,
    pending_lift: Vec<Pt>,
    pending: Option<Pending>,
    pub confirm_after: Duration,
    known: Option<Vec<Option<Colour>>>,
    from_camera: Vec<Pt>,
    pub place: Vec<(Pt, Colour)>,
    pub computer: Option<Colour>,
}

pub fn diff_lines(d: &[Diff]) -> String {
    d.iter().take(12).map(|x| format!("  {}.", x.words())).collect::<Vec<_>>().join("\n")
        + &if d.len() > 12 { format!("\n  ... and {} more points.", d.len() - 12) } else { String::new() }
}

pub fn moves_words(ms: &[Move]) -> String {
    ms.iter().map(|m| format!("{} {}", an::colour_words(m.player.unwrap_or(Colour::B)), m.gtp())).collect::<Vec<_>>().join(", ")
}

impl Session {
    pub fn new(need: u32) -> Session {
        Session {
            reader: None,
            need: need.max(1),
            last: None,
            last_verdict: None,
            run: 0,
            phase: Phase::Setup,
            note: String::new(),
            lift: Vec::new(),
            pending_lift: Vec::new(),
            pending: None,
            confirm_after: CONFIRM_STILL,
            known: None,
            from_camera: Vec::new(),
            place: Vec::new(),
            computer: None,
        }
    }

    pub fn place_words(&self, who: &str) -> String {
        if self.place.is_empty() {
            return String::new();
        }
        let stones: Vec<String> = self.place.iter().map(|&(p, c)| format!("{} {}", an::colour_words(c), an::point_name(p))).collect();
        let puts: Vec<String> =
            self.place.iter().map(|&(p, c)| format!("a {} stone on {}", an::colour_words(c).to_lowercase(), an::point_name(p))).collect();
        let mut s = format!("{who} played {}: put {} on the real board.", stones.join(", "), puts.join(" and "));
        if !self.lift.is_empty() {
            s.push_str(&format!(" Take the captured stones off: {}.", an::point_list(&self.lift)));
        }
        s
    }

    pub fn observe(&mut self, r: &Reading, game: &Game) {
        if self.phase != Phase::Setup {
            self.track_game(game, &r.cells);
        }
    }

    fn track_game(&mut self, game: &Game, cells: &[Cell]) {
        let pos = an::position(game);
        let n = an::size_of(game);
        let pt = |i: usize| ((i % n) as i32, (i / n) as i32);
        let known = self.known.take().filter(|k| k.len() == pos.len()).unwrap_or_else(|| vec![None; pos.len()]);
        {
            for i in 0..pos.len() {
                match (known[i], pos[i]) {
                    (None, Some(c))
                        if self.computer == Some(c)
                            && !self.from_camera.contains(&pt(i))
                            && cells.get(i).and_then(|x| x.seen.colour()) != Some(c) =>
                    {
                        self.place.push((pt(i), c));
                    }
                    (Some(_), None) if self.computer.is_some() && !self.lift.contains(&pt(i)) => self.lift.push(pt(i)),
                    _ => {}
                }
            }
        }
        self.place.retain(|&(p, c)| {
            let i = p.1 as usize * n + p.0 as usize;
            pos.get(i) == Some(&Some(c)) && cells.get(i).and_then(|x| x.seen.colour()) != Some(c)
        });
        self.from_camera.clear();
        self.known = Some(pos);
    }

    pub fn start(&mut self, reader: Reader) {
        let (after, computer) = (self.confirm_after, self.computer);
        *self = Session::new(self.need);
        self.confirm_after = after;
        self.computer = computer;
        self.reader = Some(reader);
        self.phase = Phase::Watching;
    }

    pub fn feed(&mut self, r: &Reading, game: &Game, over: bool) -> Option<Vec<Move>> {
        self.feed_at(r, game, over, Instant::now())
    }

    pub fn moving(&mut self) {
        self.pending = None;
    }

    pub fn pending(&self) -> Option<&Pending> {
        self.pending.as_ref()
    }

    pub fn verdict(&self) -> Option<&Verdict> {
        self.last_verdict.as_ref()
    }

    pub fn feed_at(&mut self, r: &Reading, game: &Game, over: bool, now: Instant) -> Option<Vec<Move>> {
        if self.phase == Phase::Setup {
            return None;
        }
        self.track_game(game, &r.cells);
        let placed;
        let r = if self.place.is_empty() {
            r
        } else {
            let mut c = r.clone();
            let n = an::size_of(game);
            for &(p, col) in &self.place {
                let i = p.1 as usize * n + p.0 as usize;
                if let Some(x) = c.cells.get_mut(i).filter(|x| matches!(x.seen, Seen::Empty | Seen::Unknown)) {
                    *x = Cell::sure(Seen::of(Some(col)));
                }
            }
            placed = c;
            &placed
        };
        self.last = Some(r.cells.clone());
        if over {
            self.phase = Phase::Over;
            return None;
        }
        let verdict = an::infer(game, &r.cells, &self.lift);
        if self.last_verdict.as_ref() == Some(&verdict) {
            self.run += 1;
        } else {
            self.last_verdict = Some(verdict.clone());
            self.run = 1;
        }
        let need = self.need;
        match &verdict {
            Verdict::Moves { moves, .. } | Verdict::Unsure { moves, .. } => {
                if self.pending.as_ref().is_none_or(|p| &p.moves != moves) {
                    self.pending = Some(Pending { moves: moves.clone(), since: now, sure: 0, faint: 0 });
                }
                if let Some(p) = self.pending.as_mut() {
                    if matches!(verdict, Verdict::Moves { .. }) {
                        p.sure += 1;
                    } else {
                        p.faint += 1;
                    }
                }
            }
            _ => self.pending = None,
        }
        let (sure, faint, still) = self.pending.as_ref().map_or((0, 0, Duration::ZERO), |p| (p.sure, p.faint, now.saturating_duration_since(p.since)));
        match verdict {
            Verdict::Occluded { .. } => {
                self.note = "Something is over the board: waiting for a clear view.".into();
            }
            Verdict::Same { lift } if self.run >= need => {
                self.lift = lift;
                self.note = if self.lift.is_empty() || self.run < 2 * need {
                    String::new()
                } else {
                    format!("Take the captured stones off the board: {}.", an::point_list(&self.lift))
                };
                if matches!(self.phase, Phase::Fix { .. } | Phase::Confirm { .. }) {
                    self.phase = Phase::Watching;
                }
                if let Some(rd) = self.reader.as_mut().filter(|_| self.place.is_empty()) {
                    rd.learn_stones(r, &an::position(game));
                }
            }
            Verdict::Moves { moves, lift } if sure >= need => {
                self.note.clear();
                self.phase = Phase::Watching;
                self.pending_lift = lift;
                self.pending = None;
                self.from_camera.extend(moves.iter().filter_map(|m| m.coords));
                return Some(moves);
            }
            Verdict::Unsure { moves, unread, lift } if faint >= need && still >= self.confirm_after => {
                self.note.clear();
                self.pending_lift = lift;
                self.phase = Phase::Confirm { moves, unread, pass: false };
            }
            Verdict::PassAndMove { moves, lift } if self.run >= need => {
                self.note.clear();
                self.pending_lift = lift;
                self.phase = Phase::Confirm { moves, unread: vec![], pass: true };
            }
            Verdict::Illegal { at, colour, why } if self.run >= need => {
                self.note = format!(
                    "That stone is not legal here ({why}). Take the {} stone on {} off the board; nothing was recorded.",
                    an::colour_words(colour).to_lowercase(),
                    an::point_name(at)
                );
            }
            Verdict::Mismatch { diffs, note } if self.run >= (3 * need).max(MISMATCH_READS) => {
                self.note.clear();
                self.phase = Phase::Fix { diffs, note };
            }
            _ => {}
        }
        None
    }

    pub fn played(&mut self) {
        let p = std::mem::take(&mut self.pending_lift);
        for x in p {
            if !self.lift.contains(&x) {
                self.lift.push(x);
            }
        }
    }

    pub fn confirm(&mut self) -> Option<Vec<Move>> {
        let Phase::Confirm { moves, .. } = &self.phase else { return None };
        let m = moves.clone();
        self.phase = Phase::Watching;
        self.pending = None;
        self.from_camera.extend(m.iter().filter_map(|x| x.coords));
        Some(m)
    }

    pub fn fix_now(&mut self, game: &Game) -> bool {
        let Some(seen) = &self.last else {
            self.note = "The camera has no steady picture of the board yet.".into();
            return false;
        };
        let d = an::diffs(game, seen, &self.lift);
        if d.is_empty() {
            self.note = "The real board matches the game.".into();
            return false;
        }
        self.phase = Phase::Fix {
            diffs: d,
            note: "Put the real board right (the camera looks again by itself), or take back the last move in the game.".into(),
        };
        true
    }

    pub fn look_again(&mut self) {
        if self.phase != Phase::Setup && self.phase != Phase::Over {
            self.phase = Phase::Watching;
        }
        self.last = None;
        self.last_verdict = None;
        self.run = 0;
        self.pending = None;
        self.note.clear();
    }

    pub fn taken_back(&mut self) {
        self.lift.clear();
        self.pending_lift.clear();
        self.look_again();
    }

    pub fn last(&self) -> Option<&Vec<Cell>> {
        self.last.as_ref()
    }
}
