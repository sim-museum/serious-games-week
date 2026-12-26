// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub type Pt = [f64; 2];
pub type Rect = [f64; 4];

#[derive(Clone, Debug, PartialEq)]
pub struct Pen(pub String, pub f64, pub bool);

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Fill { r: Rect, col: String },
    Rect { r: Rect, pen: Pen, brush: Option<String> },
    Line { a: Pt, b: Pt, pen: Pen },
    Point { a: Pt, pen: Pen },
    Path { pts: Vec<Pt>, pen: Pen },
    Ellipse { c: Pt, r: Pt, pen: Pen, brush: Option<String> },
    Poly { pts: Vec<Pt>, pen: Pen, brush: Option<String> },
    GBox { r: Rect, top: String, bot: String, horiz: bool, radius: f64, edge: Pen },
    Text { at: Pt, s: String, pen: Pen, pt: f64, bold: bool },
    TextR { r: Rect, flags: u32, s: String, pen: Pen, bold: bool, pt: f64 },
    Save,
    Restore,
    Clip { r: Rect },
    Translate { x: f64, y: f64 },
    Rotate { a: f64 },
}

pub const ALIGN_LEFT: u32 = 1;
pub const ALIGN_RIGHT: u32 = 2;
pub const ALIGN_HCENTER: u32 = 4;
pub const ALIGN_VCENTER: u32 = 128;
pub const ALIGN_CENTER: u32 = ALIGN_HCENTER | ALIGN_VCENTER;

pub fn rgb(c: &str) -> String {
    c.to_string()
}
pub fn rgba(c: &str, a: u8) -> String {
    format!("{c}/{a}")
}
pub fn from_rgbf(r: f64, g: f64, b: f64) -> String {
    let q = |x: f64| (x * 255.0 + 0.5).floor() as u8;
    format!("#{:02x}{:02x}{:02x}", q(r), q(g), q(b))
}

pub fn advance(s: &str, pt: f64) -> f64 {
    0.5 * pt * 96.0 / 72.0 * s.chars().count() as f64
}

pub fn elided(s: &str, pt: f64, w: f64) -> String {
    if advance(s, pt) <= w {
        return s.to_string();
    }
    let n = ((w / (0.5 * pt * 96.0 / 72.0)) as i64 - 1).max(0) as usize;
    let mut t: String = s.chars().take(n).collect();
    t.push('\u{2026}');
    t
}

pub struct Painter {
    pub ops: Vec<Op>,
    pen: Pen,
    brush: Option<String>,
    pub pt: f64,
    pub bold: bool,
    stack: Vec<(Pen, Option<String>, f64, bool)>,
}

impl Default for Painter {
    fn default() -> Self {
        Painter { ops: vec![], pen: Pen("#000000".into(), 1.0, false), brush: None, pt: 9.0, bold: false, stack: vec![] }
    }
}

pub fn r4(x: f64) -> f64 {
    (x * 1e4).round() / 1e4
}

impl Painter {
    pub fn new() -> Painter {
        Painter::default()
    }
    pub fn set_font(&mut self, pt: f64, bold: bool) {
        self.pt = pt;
        self.bold = bold;
    }
    pub fn set_pen(&mut self, col: &str, w: f64) {
        self.pen = Pen(col.to_string(), r4(w), false);
    }
    pub fn set_pen_round(&mut self, col: &str, w: f64) {
        self.pen = Pen(col.to_string(), r4(w), true);
    }
    pub fn no_pen(&mut self) {
        self.pen = Pen("none".into(), 0.0, false);
    }
    pub fn set_brush(&mut self, col: &str) {
        self.brush = Some(col.to_string());
    }
    pub fn no_brush(&mut self) {
        self.brush = None;
    }
    pub fn save(&mut self) {
        self.stack.push((self.pen.clone(), self.brush.clone(), self.pt, self.bold));
        self.ops.push(Op::Save);
    }
    pub fn restore(&mut self) {
        if let Some((p, b, pt, bold)) = self.stack.pop() {
            self.pen = p;
            self.brush = b;
            self.pt = pt;
            self.bold = bold;
        }
        self.ops.push(Op::Restore);
    }
    pub fn translate(&mut self, x: f64, y: f64) {
        self.ops.push(Op::Translate { x: r4(x), y: r4(y) });
    }
    pub fn rotate(&mut self, a: f64) {
        self.ops.push(Op::Rotate { a: r4(a) });
    }
    pub fn clip(&mut self, r: Rect) {
        self.ops.push(Op::Clip { r: r.map(r4) });
    }
    pub fn fill_rect(&mut self, r: Rect, col: &str) {
        self.ops.push(Op::Fill { r: r.map(r4), col: col.to_string() });
    }
    pub fn rect(&mut self, r: Rect) {
        self.ops.push(Op::Rect { r: r.map(r4), pen: self.pen.clone(), brush: self.brush.clone() });
    }
    pub fn line(&mut self, a: Pt, b: Pt) {
        self.ops.push(Op::Line { a: a.map(r4), b: b.map(r4), pen: self.pen.clone() });
    }
    pub fn point(&mut self, a: Pt) {
        self.ops.push(Op::Point { a: a.map(r4), pen: self.pen.clone() });
    }
    pub fn path(&mut self, pts: &[Pt]) {
        let mut v: Vec<Pt> = Vec::with_capacity(pts.len());
        for p in pts {
            if v.last() != Some(p) {
                v.push(*p);
            }
        }
        self.ops.push(Op::Path { pts: v.iter().map(|p| p.map(r4)).collect(), pen: self.pen.clone() });
    }
    pub fn ellipse(&mut self, c: Pt, rx: f64, ry: f64) {
        self.ops.push(Op::Ellipse { c: c.map(r4), r: [r4(rx), r4(ry)], pen: self.pen.clone(), brush: self.brush.clone() });
    }
    pub fn polygon(&mut self, pts: &[Pt]) {
        self.ops.push(Op::Poly { pts: pts.iter().map(|p| p.map(r4)).collect(), pen: self.pen.clone(), brush: self.brush.clone() });
    }
    pub fn gbox(&mut self, r: Rect, top: &str, bot: &str, horiz: bool, radius: f64, edge: &str, edge_w: f64) {
        self.ops.push(Op::GBox { r: r.map(r4), top: top.into(), bot: bot.into(), horiz, radius: r4(radius), edge: Pen(edge.into(), r4(edge_w), false) });
    }
    pub fn text(&mut self, at: Pt, s: &str) {
        self.ops.push(Op::Text { at: at.map(r4), s: s.to_string(), pen: self.pen.clone(), pt: self.pt, bold: self.bold });
    }
    pub fn text_r(&mut self, r: Rect, flags: u32, s: &str) {
        self.ops.push(Op::TextR { r: r.map(r4), flags, s: s.to_string(), pen: self.pen.clone(), bold: self.bold, pt: self.pt });
    }
    pub fn advance(&self, s: &str) -> f64 {
        advance(s, self.pt)
    }
    pub fn elided(&self, s: &str, w: f64) -> String {
        elided(s, self.pt, w)
    }
}

pub fn poly_path(p: &mut Painter, pts: impl IntoIterator<Item = Pt>) {
    let v: Vec<Pt> = pts.into_iter().collect();
    p.path(&v);
}

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}
fn near_all(a: &[f64], b: &[f64], tol: f64) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| near(*x, *y, tol))
}
fn pen_eq(a: &Pen, b: &Pen, tol: f64) -> bool {
    a.0 == b.0 && near(a.1, b.1, tol) && a.2 == b.2
}
fn pts_eq(a: &[Pt], b: &[Pt], tol: f64) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| near_all(x, y, tol))
}

pub fn op_eq(a: &Op, b: &Op, tol: f64) -> bool {
    use Op::*;
    match (a, b) {
        (Fill { r: r1, col: c1 }, Fill { r: r2, col: c2 }) => near_all(r1, r2, tol) && c1 == c2,
        (Rect { r: r1, pen: p1, brush: b1 }, Rect { r: r2, pen: p2, brush: b2 }) => near_all(r1, r2, tol) && pen_eq(p1, p2, tol) && b1 == b2,
        (Line { a: a1, b: b1, pen: p1 }, Line { a: a2, b: b2, pen: p2 }) => near_all(a1, a2, tol) && near_all(b1, b2, tol) && pen_eq(p1, p2, tol),
        (Point { a: a1, pen: p1 }, Point { a: a2, pen: p2 }) => near_all(a1, a2, tol) && pen_eq(p1, p2, tol),
        (Path { pts: a1, pen: p1 }, Path { pts: a2, pen: p2 }) => pts_eq(a1, a2, tol) && pen_eq(p1, p2, tol),
        (Ellipse { c: c1, r: r1, pen: p1, brush: b1 }, Ellipse { c: c2, r: r2, pen: p2, brush: b2 }) => {
            near_all(c1, c2, tol) && near_all(r1, r2, tol) && pen_eq(p1, p2, tol) && b1 == b2
        }
        (Poly { pts: a1, pen: p1, brush: b1 }, Poly { pts: a2, pen: p2, brush: b2 }) => pts_eq(a1, a2, tol) && pen_eq(p1, p2, tol) && b1 == b2,
        (Text { at: a1, s: s1, pen: p1, bold: b1, .. }, Text { at: a2, s: s2, pen: p2, bold: b2, .. }) => {
            near_all(a1, a2, tol) && s1 == s2 && pen_eq(p1, p2, tol) && b1 == b2
        }
        (TextR { r: r1, flags: f1, s: s1, pen: p1, bold: b1, .. }, TextR { r: r2, flags: f2, s: s2, pen: p2, bold: b2, .. }) => {
            near_all(r1, r2, tol) && f1 == f2 && s1 == s2 && pen_eq(p1, p2, tol) && b1 == b2
        }
        (GBox { r: r1, top: t1, bot: b1, horiz: h1, radius: d1, edge: e1 }, GBox { r: r2, top: t2, bot: b2, horiz: h2, radius: d2, edge: e2 }) => {
            near_all(r1, r2, tol) && t1 == t2 && b1 == b2 && h1 == h2 && near(*d1, *d2, tol) && pen_eq(e1, e2, tol)
        }
        (Save, Save) | (Restore, Restore) => true,
        (Clip { r: r1 }, Clip { r: r2 }) => near_all(r1, r2, tol),
        (Translate { x: x1, y: y1 }, Translate { x: x2, y: y2 }) => near(*x1, *x2, tol) && near(*y1, *y2, tol),
        (Rotate { a: a1 }, Rotate { a: a2 }) => near(*a1, *a2, tol),
        _ => false,
    }
}

pub fn first_diff(rust: &[Op], python: &[Op], tol: f64) -> Option<String> {
    for (i, (a, b)) in rust.iter().zip(python).enumerate() {
        if !op_eq(a, b, tol) {
            if let (Op::Path { pts: p, pen: q }, Op::Path { pts: r, pen: s }) = (a, b) {
                if let Some(j) = p.iter().zip(r).position(|(x, y)| !near_all(x, y, tol)) {
                    return Some(format!("op {i}: path point {j} of {} / {}: rust {:?} python {:?}, pens {q:?} {s:?}", p.len(), r.len(), p[j], r[j]));
                }
                return Some(format!("op {i}: path of {} points in rust, {} in python, pens {q:?} {s:?}", p.len(), r.len()));
            }
            let (x, y) = (format!("{a:?}"), format!("{b:?}"));
            return Some(format!("op {i}: rust {}\n  python {}", &x[..x.len().min(300)], &y[..y.len().min(300)]));
        }
    }
    if rust.len() != python.len() {
        return Some(format!("{} ops in rust, {} in python", rust.len(), python.len()));
    }
    None
}
