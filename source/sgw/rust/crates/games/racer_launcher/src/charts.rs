// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::scene::*;
use crate::ui::{SBox, SFill, SLabel, SPath, SScene};
use slint::{Color, ModelRc, SharedString, VecModel};

fn colour(s: &str) -> Color {
    let (hex, a) = match s.split_once('/') {
        Some((h, a)) => (h, a.parse::<u8>().unwrap_or(255)),
        None => (s, 255),
    };
    let v = |i: usize| u8::from_str_radix(hex.get(1 + 2 * i..3 + 2 * i).unwrap_or("00"), 16).unwrap_or(0);
    if s == "none" { Color::from_argb_u8(0, 0, 0, 0) } else { Color::from_argb_u8(a, v(0), v(1), v(2)) }
}

fn clip_seg(a: Pt, b: Pt, r: Rect) -> Option<(Pt, Pt)> {
    let (x0, y0, x1, y1) = (r[0], r[1], r[0] + r[2], r[1] + r[3]);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [(-dx, a[0] - x0), (dx, x1 - a[0]), (-dy, a[1] - y0), (dy, y1 - a[1])] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                if t > t1 {
                    return None;
                }
                t0 = t0.max(t);
            } else {
                if t < t0 {
                    return None;
                }
                t1 = t1.min(t);
            }
        }
    }
    Some(([a[0] + t0 * dx, a[1] + t0 * dy], [a[0] + t1 * dx, a[1] + t1 * dy]))
}

fn poly_d(pts: &[Pt], closed: bool, clip: Option<Rect>) -> String {
    use std::fmt::Write;
    let mut d = String::new();
    match clip {
        None => {
            for (i, p) in pts.iter().enumerate() {
                let _ = write!(d, "{}{:.2} {:.2} ", if i == 0 { "M" } else { "L" }, p[0], p[1]);
            }
            if closed {
                d.push('Z');
            }
        }
        Some(r) => {
            let mut at: Option<Pt> = None;
            for w in pts.windows(2) {
                if let Some((a, b)) = clip_seg(w[0], w[1], r) {
                    if at != Some(a) {
                        let _ = write!(d, "M{:.2} {:.2} ", a[0], a[1]);
                    }
                    let _ = write!(d, "L{:.2} {:.2} ", b[0], b[1]);
                    at = Some(b);
                } else {
                    at = None;
                }
            }
        }
    }
    d
}

fn ellipse_d(c: Pt, r: Pt) -> String {
    format!("M{:.2} {:.2} A{:.2} {:.2} 0 1 0 {:.2} {:.2} A{:.2} {:.2} 0 1 0 {:.2} {:.2} Z ", c[0] - r[0], c[1], r[0], r[1], c[0] + r[0], c[1], r[0], r[1], c[0] - r[0], c[1])
}

#[derive(Clone, Copy, Default)]
struct Xf {
    tx: f64,
    ty: f64,
    rot: f64,
}

#[derive(Default, Debug, Clone)]
pub struct Layers {
    pub fills: Vec<([f64; 4], String)>,
    pub boxes: Vec<([f64; 4], String, String, bool, f64, String, f64)>,
    pub paths: Vec<(String, String, f64, String, bool)>,
    pub labels: Vec<(f64, f64, f64, f64, String, String, f64, bool, i32, i32, f64)>,
}

pub fn layers(ops: &[Op]) -> Layers {
    let mut out = Layers::default();
    let mut xf = Xf::default();
    let mut xfs: Vec<(Xf, Option<Rect>)> = vec![];
    let mut clip: Option<Rect> = None;
    let mut i = 0;
    let stroke = |pen: &Pen| -> (String, f64) { (pen.0.clone(), pen.1) };
    while i < ops.len() {
        match &ops[i] {
            Op::Save => xfs.push((xf, clip)),
            Op::Restore => {
                if let Some((x, c)) = xfs.pop() {
                    xf = x;
                    clip = c;
                }
            }
            Op::Clip { r } => clip = Some(*r),
            Op::Translate { x, y } => {
                xf.tx += x;
                xf.ty += y;
            }
            Op::Rotate { a } => xf.rot += a,
            Op::Fill { r, col } => out.fills.push((*r, col.clone())),
            Op::GBox { r, top, bot, horiz, radius, edge } => out.boxes.push(([r[0] + xf.tx, r[1] + xf.ty, r[2], r[3]], top.clone(), bot.clone(), *horiz, *radius, edge.0.clone(), edge.1)),
            Op::Rect { r, pen, brush } => {
                if let Some(b) = brush {
                    out.boxes.push(([r[0] + xf.tx, r[1] + xf.ty, r[2], r[3]], b.clone(), b.clone(), false, 0.0, "none".into(), 0.0));
                }
                if pen.0 != "none" {
                    let pts = [[r[0], r[1]], [r[0] + r[2], r[1]], [r[0] + r[2], r[1] + r[3]], [r[0], r[1] + r[3]]];
                    let (c, w) = stroke(pen);
                    out.paths.push((poly_d(&pts, true, None), c, w, "none".into(), false));
                }
            }
            Op::Line { a, b, pen } => {
                let (c, w) = stroke(pen);
                let d = poly_d(&[*a, *b], false, clip);
                if !d.is_empty() {
                    out.paths.push((d, c, w, "none".into(), pen.2));
                }
            }
            Op::Point { a, pen } => out.paths.push((ellipse_d(*a, [pen.1 / 2.0, pen.1 / 2.0]), "none".into(), 0.0, pen.0.clone(), false)),
            Op::Path { pts, pen } => {
                let (c, w) = stroke(pen);
                if pts.len() >= 2 {
                    let d = poly_d(pts, false, clip);
                    if !d.is_empty() {
                        out.paths.push((d, c, w, "none".into(), pen.2));
                    }
                }
            }
            Op::Ellipse { .. } => {
                let (pen0, brush0) = match &ops[i] {
                    Op::Ellipse { pen, brush, .. } => (pen.clone(), brush.clone()),
                    _ => unreachable!(),
                };
                let mut d = String::new();
                while let Some(Op::Ellipse { c, r, pen, brush }) = ops.get(i) {
                    if *pen != pen0 || *brush != brush0 {
                        break;
                    }
                    d += &ellipse_d(*c, *r);
                    i += 1;
                }
                let (c, w) = stroke(&pen0);
                out.paths.push((d, c, w, brush0.unwrap_or_else(|| "none".into()), false));
                continue;
            }
            Op::Poly { .. } => {
                let (pen0, brush0) = match &ops[i] {
                    Op::Poly { pen, brush, .. } => (pen.clone(), brush.clone()),
                    _ => unreachable!(),
                };
                let mut d = String::new();
                while let Some(Op::Poly { pts, pen, brush }) = ops.get(i) {
                    if *pen != pen0 || *brush != brush0 {
                        break;
                    }
                    let pts: Vec<Pt> = pts.iter().map(|q| [q[0] + xf.tx, q[1] + xf.ty]).collect();
                    d += &poly_d(&pts, true, None);
                    i += 1;
                }
                let (c, w) = stroke(&pen0);
                out.paths.push((d, c, w, brush0.unwrap_or_else(|| "none".into()), pen0.2));
                continue;
            }
            Op::Text { at, s, pen, pt, bold } => {
                let px = pt * 96.0 / 72.0;
                let wd = advance(s, *pt) + 12.0;
                if xf.rot != 0.0 {
                    let (cx, cy) = (xf.tx + at[0] - 0.3 * px * 1.25, xf.ty + at[1] - advance(s, *pt) / 2.0);
                    out.labels.push((cx - wd / 2.0, cy - px * 0.625, wd, px * 1.25, s.clone(), pen.0.clone(), px, *bold, 0, 1, xf.rot));
                } else {
                    out.labels.push((xf.tx + at[0], xf.ty + at[1] - 0.95 * px, wd, px * 1.3, s.clone(), pen.0.clone(), px, *bold, 0, 0, 0.0));
                }
            }
            Op::TextR { r, flags, s, pen, bold, pt } => {
                let ha = if flags & ALIGN_HCENTER != 0 { 1 } else if flags & ALIGN_RIGHT != 0 { 2 } else { 0 };
                let va = if flags & ALIGN_VCENTER != 0 { 1 } else { 0 };
                out.labels.push((xf.tx + r[0], xf.ty + r[1], r[2], r[3], s.clone(), pen.0.clone(), pt * 96.0 / 72.0, *bold, ha, va, 0.0));
            }
        }
        i += 1;
    }
    out
}

pub fn to_scene(l: &Layers) -> SScene {
    let f = |x: f64| x as f32;
    SScene {
        boxes: ModelRc::new(VecModel::from(l.boxes.iter().map(|(r, t, b, h, rad, ec, ew)| SBox { x: f(r[0]), y: f(r[1]), w: f(r[2]), h: f(r[3]), c1: colour(t), c2: colour(b), horiz: *h, radius: f(*rad), bc: colour(ec), bw: f(*ew) }).collect::<Vec<_>>())),
        fills: ModelRc::new(VecModel::from(l.fills.iter().map(|(r, c)| SFill { x: f(r[0]), y: f(r[1]), w: f(r[2]), h: f(r[3]), c: colour(c) }).collect::<Vec<_>>())),
        paths: ModelRc::new(VecModel::from(l.paths.iter().map(|(d, s, w, fl, round)| SPath { d: SharedString::from(d.as_str()), stroke: colour(s), sw: f(*w), fill: colour(fl), round: *round }).collect::<Vec<_>>())),
        labels: ModelRc::new(VecModel::from(
            l.labels.iter().map(|(x, y, w, h, t, c, px, bold, ha, va, rot)| SLabel { x: f(*x), y: f(*y), w: f(*w), h: f(*h), t: SharedString::from(t.as_str()), c: colour(c), fs: f(*px), bold: *bold, ha: *ha, va: *va, rot: f(*rot) }).collect::<Vec<_>>(),
        )),
    }
}

pub fn scene_of(p: &Painter) -> SScene {
    to_scene(&layers(&p.ops))
}
