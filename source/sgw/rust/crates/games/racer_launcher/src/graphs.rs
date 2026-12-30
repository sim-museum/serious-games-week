// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analyser::{GRID_M, Lap, Replay, delta, interp};
use crate::scene::*;

pub const LAP_COLOURS: [&str; 5] = ["#4fc3f7", "#ffb74d", "#81c784", "#e57373", "#ba68c8"];

pub const GRAPH_CHANNELS: [(&str, &str, &str, bool); 10] = [
    ("kmh", "Speed", "km/h", false),
    ("delta", "Time diff", "s", false),
    ("throttle", "Throttle", "", true),
    ("brake", "Brake", "", true),
    ("steer", "Steering", "", true),
    ("gear", "Gear", "", true),
    ("rpm", "RPM", "", true),
    ("glat", "Lateral g", "g", false),
    ("glong", "Long. g", "g", false),
    ("lateral", "Road pos.", "m", false),
];
pub const DEFAULT_CHANNELS: [&str; 6] = ["kmh", "delta", "throttle", "brake", "steer", "glat"];

pub fn fmt_g(x: f64, prec: usize) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let prec = prec.max(1);
    if x == 0.0 {
        return if x.is_sign_negative() { "-0".into() } else { "0".into() };
    }
    let e = format!("{:.*e}", prec - 1, x);
    let (mant, exp) = e.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let strip = |s: &str| -> String {
        if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() }
    };
    if exp < -4 || exp >= prec as i32 {
        format!("{}e{}{:02}", strip(mant), if exp < 0 { '-' } else { '+' }, exp.abs())
    } else {
        strip(&format!("{:.*}", (prec as i32 - 1 - exp).max(0) as usize, x))
    }
}

pub fn fmt_f(x: f64, d: usize) -> String {
    if x.is_nan() {
        "nan".into()
    } else if x.is_infinite() {
        if x > 0.0 { "inf".into() } else { "-inf".into() }
    } else {
        format!("{x:.d$}")
    }
}

fn nearest_time(t: &[f64], x: f64, i0: usize, i1: usize) -> usize {
    let (mut lo, mut hi) = (i0.saturating_sub(1), (t.len() - 1).min(i1));
    while lo < hi {
        let m = (lo + hi) / 2;
        if t[m] < x {
            lo = m + 1;
        } else {
            hi = m;
        }
    }
    lo
}

#[derive(Clone, Debug)]
pub struct MapView {
    pub zoom: f64,
    pub pan: [f64; 2],
    pub cursor_d: Option<f64>,
    pub speed_diff: bool,
    pub anim_t: Option<f64>,
}
impl Default for MapView {
    fn default() -> Self {
        MapView { zoom: 1.0, pan: [0.0, 0.0], cursor_d: None, speed_diff: false, anim_t: None }
    }
}

impl MapView {
    pub fn wheel(&mut self, up: bool) {
        self.zoom = (self.zoom * if up { 1.25 } else { 0.8 }).clamp(0.5, 40.0);
    }
    pub fn reset(&mut self) {
        self.zoom = 1.0;
        self.pan = [0.0, 0.0];
    }
}

pub fn lap_pose(rep: &Replay, lp: &Lap, t: f64) -> (f64, f64, f64, f64) {
    let tt = lp.t0 + t.max(0.0).min(lp.time.unwrap_or(lp.t1 - lp.t0));
    let tv = &rep.t;
    let c = &rep.cars[lp.car];
    let mut j = nearest_time(tv, tt, lp.i0, lp.i1);
    let lo = if lp.start { lp.i0 } else { lp.i0 - 1 };
    j = lo.max(j.min(tv.len() - 2));
    if tv[j] > tt && j > 0 {
        j -= 1;
    }
    let a = if tv[j + 1] > tv[j] { ((tt - tv[j]) / (tv[j + 1] - tv[j])).clamp(0.0, 1.0) } else { 0.0 };
    let x = c.x[j] + a * (c.x[j + 1] - c.x[j]);
    let z = c.z[j] + a * (c.z[j + 1] - c.z[j]);
    (x, z, c.x[j + 1] - c.x[j], c.z[j + 1] - c.z[j])
}

pub fn lap_dist(lp: &Lap, t: f64) -> f64 {
    let ts = lp.chan("time").unwrap();
    let d = &lp.dist;
    if t >= *ts.last().unwrap() {
        d.last().unwrap() + (t - ts.last().unwrap()) * 1e-3
    } else {
        interp(ts, d, &[t])[0]
    }
}

pub fn anim_len(laps: &[&Lap]) -> f64 {
    laps.iter().filter(|l| !l.dist.is_empty()).map(|l| l.time.unwrap_or(l.t1 - l.t0)).fold(0.0, f64::max)
}

pub fn draw_map(p: &mut Painter, rep: &Replay, laps: &[&Lap], mv: &MapView, w: f64, h: f64) {
    p.fill_rect([0.0, 0.0, w, h], "#0b1218");
    let refl = &rep.h.refline;
    let pts: Vec<[f64; 2]> = if refl.is_empty() { laps.iter().flat_map(|lp| lp.xs.iter().zip(&lp.zs).map(|(x, z)| [*x, *z])).collect() } else { refl.clone() };
    if pts.is_empty() {
        return;
    }
    let (mut x0, mut x1, mut z0, mut z1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for q in &pts {
        x0 = x0.min(q[0]);
        x1 = x1.max(q[0]);
        z0 = z0.min(q[1]);
        z1 = z1.max(q[1]);
    }
    let (bw, bh) = ((x1 - x0).max(1.0), (z1 - z0).max(1.0));
    let s = 0.92 * (w / bw).min(h / bh) * mv.zoom;
    let (cx, cz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let f = |x: f64, z: f64| -> Pt { [w / 2.0 + mv.pan[0] + (x - cx) * s, h / 2.0 + mv.pan[1] - (z - cz) * s] };
    if !refl.is_empty() {
        let path: Vec<Pt> = refl.iter().chain(refl.iter().take(1)).map(|q| f(q[0], q[1])).collect();
        p.set_pen_round("#2a3742", 3.0f64.max(14.0 * s));
        p.path(&path);
        p.set_pen("#3e5468", 1.0);
        p.path(&path);
        let a = f(refl[0][0], refl[0][1]);
        p.set_pen("#ffffff", 2.0);
        p.ellipse(a, 4.0, 4.0);
    }
    if mv.speed_diff && laps.len() >= 2 {
        let (a, b) = (laps[0], laps[1]);
        for k in 1..a.xs.len() {
            let g = (a.dist.len() - 1).min(b.dist.len() - 1).min((a.ds[k] / GRID_M).max(0.0) as usize);
            let dv = a.chan("kmh").unwrap()[g] - b.chan("kmh").unwrap()[g];
            let m = (dv.abs() / 20.0).min(1.0);
            let col = if dv < 0.0 { from_rgbf(0.25 + 0.75 * m, 0.35, 0.3) } else { from_rgbf(0.3, 0.35 + 0.65 * m, 0.4) };
            p.set_pen_round(&col, 4.0);
            p.line(f(a.xs[k - 1], a.zs[k - 1]), f(a.xs[k], a.zs[k]));
        }
        p.set_pen("#b9c7d3", 1.0);
        p.text([10.0, 18.0], &format!("green: {} lap {} faster   \u{b7}   red: {} lap {} faster", a.driver, a.num, b.driver, b.num));
        return;
    }
    for (i, lp) in laps.iter().enumerate() {
        let col = LAP_COLOURS[i % LAP_COLOURS.len()];
        let path: Vec<Pt> = lp.xs.iter().zip(&lp.zs).map(|(x, z)| f(*x, *z)).collect();
        p.set_pen(col, 2.0);
        p.path(&path);
        if let Some(at) = mv.anim_t.filter(|_| !lp.dist.is_empty()) {
            let (x, z, dx, dz) = lap_pose(rep, lp, at);
            let (q, e) = (f(x, z), f(x + dx, z + dz));
            let (mut ux, mut uy) = (e[0] - q[0], e[1] - q[1]);
            let n = ux.hypot(uy);
            (ux, uy) = if n > 1e-9 { (ux / n, uy / n) } else { (1.0, 0.0) };
            let (vx, vy) = (-uy, ux);
            let (hl, hw) = (9.0, 4.0);
            let shape = [(hl, 0.0), (hl * 0.35, hw * 0.8), (-hl, hw), (-hl, -hw), (hl * 0.35, -hw * 0.8)];
            let poly: Vec<Pt> = shape.iter().map(|(a, b)| [q[0] + ux * a + vx * b, q[1] + uy * a + vy * b]).collect();
            p.set_brush(col);
            p.set_pen("#000000", 1.2);
            p.polygon(&poly);
            p.no_brush();
            let mine = lap_dist(lp, at);
            let rank = 1 + laps.iter().filter(|o| !std::ptr::eq(**o, *lp) && !o.dist.is_empty() && lap_dist(o, at) > mine).count();
            p.set_pen("#e8eef3", 1.0);
            p.text([q[0] + 11.0, q[1] - 8.0], &format!("P{rank}"));
        }
        if let Some(cd) = mv.cursor_d.filter(|_| !lp.dist.is_empty()) {
            let k = (lp.dist.len() - 1).min((cd / GRID_M).max(0.0) as usize);
            let fx = lp.chan("time").unwrap()[k] + lp.t0;
            let j = nearest_time(&rep.t, fx, lp.i0, lp.i1);
            let c = &rep.cars[lp.car];
            p.set_brush(col);
            p.set_pen("#000000", 1.0);
            p.ellipse(f(c.x[j], c.z[j]), 5.0, 5.0);
            p.no_brush();
        }
    }
}

#[derive(Clone, Debug)]
pub struct GraphView {
    pub enabled: Vec<bool>,
    pub x0: f64,
    pub x1: f64,
    pub cursor: Option<f64>,
    pub l: f64,
}
impl GraphView {
    pub fn new(laplen: f64) -> GraphView {
        GraphView { enabled: GRAPH_CHANNELS.iter().map(|c| DEFAULT_CHANNELS.contains(&c.0)).collect(), x0: 0.0, x1: laplen, cursor: None, l: laplen }
    }
    pub fn reset_window(&mut self) {
        self.x0 = 0.0;
        self.x1 = self.l;
    }
    pub fn d_at(&self, x: f64, w: f64) -> f64 {
        let width = w - 80.0 - 12.0;
        self.x0 + (x - 80.0) / width.max(1.0) * (self.x1 - self.x0)
    }
    pub fn wheel(&mut self, x: f64, w: f64, up: bool) {
        let d = self.d_at(x, w);
        let k = if up { 0.8 } else { 1.25 };
        self.x0 = d - (d - self.x0) * k;
        self.x1 = d + (self.x1 - d) * k;
        if self.x1 - self.x0 > self.l {
            self.reset_window();
        }
    }
    pub fn pan(&mut self, x_from: f64, x_to: f64, w: f64) {
        let dd = self.d_at(x_from, w) - self.d_at(x_to, w);
        self.x0 += dd;
        self.x1 += dd;
    }
    pub fn hover(&mut self, x: f64, w: f64) {
        self.cursor = Some(self.d_at(x, w).clamp(0.0, self.l));
    }
}

pub struct Row {
    pub key: &'static str,
    pub title: &'static str,
    pub unit: &'static str,
    pub data: Vec<Option<Vec<f64>>>,
}

pub fn rows(laps: &[&Lap], gv: &GraphView) -> Vec<Row> {
    let mut out = vec![];
    for (i, &(key, title, unit, _po)) in GRAPH_CHANNELS.iter().enumerate() {
        if !gv.enabled[i] {
            continue;
        }
        if key == "delta" {
            if laps.len() >= 2 {
                let mut data = vec![None];
                data.extend(laps[1..].iter().map(|b| Some(delta(laps[0], b))));
                out.push(Row { key, title, unit, data });
            }
            continue;
        }
        let data: Vec<Option<Vec<f64>>> = laps.iter().map(|l| l.chan(key).cloned()).collect();
        if data.iter().any(|d| d.is_some()) {
            out.push(Row { key, title, unit, data });
        }
    }
    out
}

pub fn row_range(r: &Row) -> (f64, f64) {
    let vals: Vec<f64> = r.data.iter().flatten().flatten().copied().collect();
    let (mut lo, mut hi);
    if r.key == "throttle" || r.key == "brake" {
        (lo, hi) = (0.0, 1.0);
    } else {
        (lo, hi) = if vals.is_empty() { (0.0, 1.0) } else { (vals.iter().copied().fold(f64::MAX, f64::min), vals.iter().copied().fold(f64::MIN, f64::max)) };
        if r.key == "delta" {
            let m = lo.abs().max(hi.abs()).max(0.05);
            (lo, hi) = (-m, m);
        }
        if hi - lo < 1e-6 {
            hi = lo + 1.0;
        }
        let pad = 0.06 * (hi - lo);
        lo -= pad;
        hi += pad;
    }
    (lo, hi)
}

pub fn draw_graphs(p: &mut Painter, laps: &[&Lap], gv: &GraphView, w: f64, h: f64) {
    p.fill_rect([0.0, 0.0, w, h], "#0b1218");
    let rws = rows(laps, gv);
    if rws.is_empty() || laps.is_empty() {
        p.set_pen("#8aa0b2", 1.0);
        p.text_r([0.0, 0.0, w, h], ALIGN_CENTER, "Tick laps on the left to compare them.");
        return;
    }
    let (left, right, top, gap) = (80.0, 12.0, 6.0, 6.0);
    let rh = (h - top - 18.0 - gap * (rws.len() as f64 - 1.0)) / rws.len() as f64;
    let ww = w - left - right;
    let x = |d: f64| left + (d - gv.x0) / (gv.x1 - gv.x0).max(1e-6) * ww;
    p.set_font(8.0, false);
    for (r, row) in rws.iter().enumerate() {
        let y0 = top + r as f64 * (rh + gap);
        p.fill_rect([left, y0, ww, rh], "#101a23");
        let (lo, hi) = row_range(row);
        let y = |v: f64| y0 + rh - (v - lo) / (hi - lo) * rh;
        p.set_pen("#8aa0b2", 1.0);
        p.text_r([4.0, y0, left - 8.0, rh], ALIGN_VCENTER, row.title.split(" (").next().unwrap());
        p.text_r([left + 4.0, y0 + 1.0, 200.0, 12.0], ALIGN_LEFT, format!("{} {}", fmt_g(hi, 4), row.unit).trim());
        p.text_r([left + 4.0, y0 + rh - 13.0, 200.0, 12.0], ALIGN_LEFT, &fmt_g(lo, 4));
        if row.key == "delta" {
            p.set_pen("#3e5468", 1.0);
            p.line([left, y(0.0)], [left + ww, y(0.0)]);
        }
        p.save();
        p.clip([left, y0, ww, rh]);
        for (i, d) in row.data.iter().enumerate() {
            let Some(d) = d.as_ref().filter(|d| !d.is_empty()) else { continue };
            let lp = laps[i];
            let pts: Vec<Pt> = lp.dist.iter().zip(d).filter(|(dist, _)| **dist >= gv.x0 - GRID_M && **dist <= gv.x1 + GRID_M).map(|(dist, v)| [x(*dist), y(*v)]).collect();
            p.set_pen(LAP_COLOURS[i % LAP_COLOURS.len()], 1.4);
            p.path(&pts);
        }
        p.restore();
        if let Some(cur) = gv.cursor {
            let k = (cur / GRID_M) as i64;
            let txt: Vec<(&str, String)> = row.data.iter().enumerate().filter_map(|(i, d)| d.as_ref().filter(|d| !d.is_empty() && k >= 0 && (k as usize) < d.len()).map(|d| (LAP_COLOURS[i % LAP_COLOURS.len()], fmt_g(d[k as usize], 3)))).collect();
            let mut xx = left + ww - 6.0;
            for (col, t) in txt.iter().rev() {
                p.set_pen(col, 1.0);
                xx -= p.advance(t);
                p.text([xx, y0 + 12.0], t);
                xx -= 8.0;
            }
        }
    }
    if let Some(cur) = gv.cursor {
        p.set_pen("#e8eef3", 1.0);
        let xc = x(cur);
        p.line([xc, top], [xc, h - 18.0]);
    }
    p.set_pen("#8aa0b2", 1.0);
    for i in 0..6 {
        let d = gv.x0 + i as f64 * (gv.x1 - gv.x0) / 5.0;
        p.text([x(d) - 14.0, h - 4.0], &format!("{d:.0} m"));
    }
}

pub fn draw_traction(p: &mut Painter, laps: &[&Lap], w: f64, h: f64) {
    p.fill_rect([0.0, 0.0, w, h], "#0b1218");
    let r = 0.45 * w.min(h);
    let (cx, cy, gmax) = (w / 2.0, h / 2.0, 2.0);
    p.set_pen("#2c3e50", 1.0);
    for g in [0.5, 1.0, 1.5, 2.0] {
        p.ellipse([cx, cy], r * g / gmax, r * g / gmax);
    }
    p.line([cx - r, cy], [cx + r, cy]);
    p.line([cx, cy - r], [cx, cy + r]);
    p.set_pen("#8aa0b2", 1.0);
    for g in [1.0, 2.0] {
        p.text([cx + r * g / gmax + 3.0, cy - 3.0], &format!("{} g", fmt_g(g, 6)));
    }
    p.text([cx - r, cy - r + 12.0], "braking \u{2193}  \u{b7}  accelerating \u{2191}  \u{b7}  left / right");
    for (i, lp) in laps.iter().enumerate() {
        let col = rgba(LAP_COLOURS[i % LAP_COLOURS.len()], 150);
        p.no_pen();
        p.set_brush(&col);
        for (gx, gy) in lp.chan("glat").unwrap().iter().zip(lp.chan("glong").unwrap()) {
            p.ellipse([cx + r * gx.clamp(-gmax, gmax) / gmax, cy - r * gy.clamp(-gmax, gmax) / gmax], 1.6, 1.6);
        }
    }
}
