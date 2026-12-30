// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::dashmodel::*;
use crate::scene::*;

pub const DW: f64 = 1024.0;
pub const DH: f64 = 768.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hot {
    NextLeft,
    NextPage,
    NextTech,
    ToggleAvg,
    Go(usize),
}

fn c(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}
fn ca(r: u8, g: u8, b: u8, a: u8) -> String {
    format!("#{r:02x}{g:02x}{b:02x}/{a}")
}
fn lighter(col: &str, pct: f64) -> String {
    let f = |i: usize| (u8::from_str_radix(&col[1 + 2 * i..3 + 2 * i], 16).unwrap_or(0) as f64 * pct / 100.0).min(255.0) as u8;
    c(f(0), f(1), f(2))
}

type G = (String, String);
fn g2(a: (u8, u8, u8), b: (u8, u8, u8)) -> G {
    (c(a.0, a.1, a.2), c(b.0, b.1, b.2))
}
fn grad(name: &str) -> G {
    match name {
        "green" => g2((242, 250, 229), (120, 236, 122)),
        "yellow" => g2((255, 251, 219), (255, 248, 24)),
        "red" => g2((255, 226, 216), (255, 34, 30)),
        "cyan" => g2((232, 252, 255), (70, 222, 250)),
        "white" => g2((252, 252, 250), (214, 218, 230)),
        "grey" => g2((232, 232, 236), (168, 170, 180)),
        "magenta" => g2((240, 0, 240), (140, 0, 140)),
        "cream" => g2((255, 252, 236), (244, 232, 160)),
        "dark" => g2((70, 74, 88), (40, 42, 54)),
        _ => g2((248, 248, 244), (172, 205, 240)),
    }
}
fn pink() -> G {
    g2((255, 120, 255), (236, 0, 236))
}

fn bg() -> String { c(118, 122, 136) }
fn panel_c() -> String { c(144, 146, 158) }
fn edge_d() -> String { c(78, 80, 92) }
fn edge_l() -> String { c(196, 198, 208) }
fn ink() -> String { c(10, 10, 16) }
fn dimink() -> String { c(112, 114, 126) }
fn white() -> String { c(255, 255, 255) }

fn num(x: f64, fmt: &str) -> String {
    if !fin(x) {
        return "---".into();
    }
    match fmt {
        "{:.0}" => format!("{x:.0}"),
        "{:.1}" => format!("{x:.1}"),
        "{:.2}" => format!("{x:.2}"),
        "{:.3}" => format!("{x:.3}"),
        "{:+.0}" => format!("{x:+.0}"),
        "{:+.1}" => format!("{x:+.1}"),
        "{:+.2}" => format!("{x:+.2}"),
        "{:+.3}" => format!("{x:+.3}"),
        _ => format!("{x:.0}"),
    }
}
fn n0(x: f64) -> String {
    num(x, "{:.0}")
}

fn seg_of(ch: char) -> &'static str {
    match ch.to_ascii_uppercase() {
        '0' => "a b c d e f", '1' => "b c", '2' => "a b d e g", '3' => "a b c d g", '4' => "b c f g", '5' => "a c d f g",
        '6' => "a c d e f g", '7' => "a b c", '8' => "a b c d e f g", '9' => "a b c d f g", '-' => "g", '_' => "d",
        'A' => "a b c e f g", 'B' => "a b c d g2 i l", 'C' => "a d e f", 'D' => "a b c d i l", 'E' => "a d e f g1 g2",
        'F' => "a e f g1", 'G' => "a c d e f g2", 'H' => "b c e f g", 'I' => "a d i l", 'J' => "b c d e", 'K' => "e f g1 j m",
        'L' => "d e f", 'M' => "b c e f h j", 'N' => "b c e f h m", 'O' => "a b c d e f", 'P' => "a b e f g",
        'Q' => "a b c d e f m", 'R' => "a b e f g m", 'S' => "a c d f g", 'T' => "a i l", 'U' => "b c d e f",
        'V' => "e f j k", 'W' => "b c e f k m", 'X' => "h j k m", 'Y' => "h j l", 'Z' => "a d j k", '+' => "g p",
        '/' => "s", '%' => "s", '\'' => "i", '=' => "g d",
        _ => "",
    }
}
const GW: f64 = 0.54;
const GT: f64 = 0.16;
const GS: f64 = 0.16;
const PW: f64 = 0.22;
const SLANT: f64 = 0.06;

fn punct(ch: char) -> bool {
    matches!(ch, '.' | ':' | ',')
}
fn adv(ch: char) -> f64 {
    if punct(ch) { PW } else { GW + GS }
}
pub fn seg_units(text: &str) -> f64 {
    let Some(last) = text.chars().last() else { return 0.0 };
    text.chars().map(adv).sum::<f64>() - if punct(last) { 0.0 } else { GS }
}

fn seg_text(p: &mut Painter, text: &str, x: f64, y: f64, h: f64, col: &str) {
    let (t, w) = (GT * h, GW * h);
    let gap = 0.08 * t;
    p.no_pen();
    p.set_brush(col);
    let sk = |px: f64, py: f64| -> Pt { [px + SLANT * (y + h - py), py] };
    let mut x = x;
    for ch in text.chars() {
        if punct(ch) {
            let r = 0.62 * t;
            let cx = x + PW * h * 0.45;
            let pts: Vec<Pt> = if ch == '.' || ch == ',' { vec![[cx, y + h - r]] } else { vec![[cx, y + h * 0.28], [cx, y + h * 0.72]] };
            for [px, py] in pts {
                let q = sk(px, py);
                p.polygon(&[[q[0] - r, q[1] - r], [q[0] + r, q[1] - r], [q[0] + r, q[1] + r], [q[0] - r, q[1] + r]]);
            }
            x += PW * h;
            continue;
        }
        let (x0, x1, y0, y1) = (x + t / 2.0, x + w - t / 2.0, y + t / 2.0, y + h - t / 2.0);
        let (ym, xm) = ((y0 + y1) / 2.0, (x0 + x1) / 2.0);
        let hs = |xa: f64, xb: f64, yy: f64| -> Vec<Pt> {
            let (a, b, s) = (xa + gap, xb - gap, t / 2.0);
            vec![sk(a, yy), sk(a + s, yy - s), sk(b - s, yy - s), sk(b, yy), sk(b - s, yy + s), sk(a + s, yy + s)]
        };
        let vs = |xx: f64, ya: f64, yb: f64| -> Vec<Pt> {
            let (a, b, s) = (ya + gap, yb - gap, t / 2.0);
            vec![sk(xx, a), sk(xx + s, a + s), sk(xx + s, b - s), sk(xx, b), sk(xx - s, b - s), sk(xx - s, a + s)]
        };
        for s in seg_of(ch).split_whitespace() {
            let geo: Option<Vec<Pt>> = match s {
                "a" => Some(hs(x0, x1, y0)), "d" => Some(hs(x0, x1, y1)), "g" => Some(hs(x0, x1, ym)), "g1" => Some(hs(x0, xm, ym)), "g2" => Some(hs(xm, x1, ym)),
                "f" => Some(vs(x0, y0, ym)), "e" => Some(vs(x0, ym, y1)), "b" => Some(vs(x1, y0, ym)), "c" => Some(vs(x1, ym, y1)),
                "i" => Some(vs(xm, y0, ym)), "l" => Some(vs(xm, ym, y1)), "p" => Some(vs(xm, y0 + 0.22 * (y1 - y0), y1 - 0.22 * (y1 - y0))),
                _ => None,
            };
            if let Some(g) = geo {
                p.polygon(&g);
                continue;
            }
            let (dx, dy, ex, ey) = match s {
                "h" => (x0, y0, xm, ym), "j" => (x1, y0, xm, ym), "k" => (x0, y1, xm, ym), "m" => (x1, y1, xm, ym), _ => (x0, y1, x1, y0),
            };
            let (vx, vy) = (ex - dx, ey - dy);
            let ln = vx.hypot(vy);
            let (ux, uy) = (vx / ln, vy / ln);
            let a = (dx + ux * t * 0.45, dy + uy * t * 0.45);
            let b = (ex - ux * t * 0.35, ey - uy * t * 0.35);
            let (nx, ny) = (-uy * t * 0.36, ux * t * 0.36);
            p.polygon(&[sk(a.0 + nx, a.1 + ny), sk(b.0 + nx, b.1 + ny), sk(b.0 - nx, b.1 - ny), sk(a.0 - nx, a.1 - ny)]);
        }
        if ch == '%' {
            let r = 0.10 * h;
            p.ellipse(sk(x0 + r, y0 + r), r, r);
            p.ellipse(sk(x1 - r, y1 - r), r, r);
        }
        x += (GW + GS) * h;
    }
}

pub struct View<'a> {
    pub p: Painter,
    pub m: &'a DashModel,
    pub hot: Vec<(Rect, Hot)>,
    pub live: bool,
    pub sx: f64,
    pub sy: f64,
    pub s: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum Al {
    C,
    L,
    R,
}

impl<'a> View<'a> {
    pub fn new(m: &'a DashModel, w: f64, h: f64, live: bool) -> View<'a> {
        let (sx, sy) = (w / DW, h / DH);
        View { p: Painter::new(), m, hot: vec![], live, sx, sy, s: sx.min(sy) }
    }

    pub fn paint(mut self) -> (Painter, Vec<(Rect, Hot)>) {
        self.p.fill_rect([0.0, 0.0, DW * self.sx, DH * self.sy], &bg());
        self.leftpanel(0.0, 0.0, 470.0, 250.0);
        self.tyres(0.0, 254.0, 410.0, 514.0);
        self.pedals(414.0, 254.0, 56.0, 514.0);
        self.split(474.0, 0.0, 550.0, 178.0);
        self.techpanel(474.0, 182.0, 550.0, 404.0);
        self.alarm(474.0, 590.0, 550.0, 178.0);
        (self.p, self.hot)
    }

    fn r(&self, x: f64, y: f64, w: f64, h: f64) -> Rect {
        [x * self.sx, y * self.sy, w * self.sx, h * self.sy]
    }
    fn pt(&self, x: f64, y: f64) -> Pt {
        [x * self.sx, y * self.sy]
    }
    fn lw(&self, w: f64) -> f64 {
        (w * self.s).max(1.0)
    }

    #[allow(clippy::too_many_arguments)]
    fn text_o(&mut self, x: f64, y: f64, w: f64, h: f64, s: &str, size: f64, col: &str, al: Al, bold: bool, outline: Option<String>) {
        if s.is_empty() {
            return;
        }
        let r = self.r(x, y, w, h);
        let mut px = (size * self.s).round().max(6.0);
        let per = if bold { 0.58 } else { 0.52 };
        let longest = s.split('\n').map(|l| l.chars().count()).max().unwrap_or(1) as f64;
        let tw = per * px * longest;
        if tw > r[2] * 0.96 {
            px = (px * r[2] * 0.96 / tw).floor().max(6.0);
        }
        self.p.set_font(px * 0.75, bold);
        let fl = match al {
            Al::C => ALIGN_CENTER,
            Al::L => ALIGN_LEFT | ALIGN_VCENTER,
            Al::R => ALIGN_RIGHT | ALIGN_VCENTER,
        };
        if let Some(o) = outline {
            let d = (self.s).max(1.0);
            self.p.set_pen(&o, 1.0);
            for (ox, oy) in [(-d, 0.0), (d, 0.0), (0.0, -d), (0.0, d)] {
                self.p.text_r([r[0] + ox, r[1] + oy, r[2], r[3]], fl, s);
            }
        }
        self.p.set_pen(col, 1.0);
        self.p.text_r(r, fl, s);
    }

    fn text(&mut self, x: f64, y: f64, w: f64, h: f64, s: &str, size: f64, col: &str, al: Al, bold: bool) {
        self.text_o(x, y, w, h, s, size, col, al, bold, None);
    }
    fn tb(&mut self, x: f64, y: f64, w: f64, h: f64, s: &str, size: f64, col: &str) {
        self.text(x, y, w, h, s, size, col, Al::C, true);
    }

    fn digits(&mut self, x: f64, y: f64, w: f64, h: f64, s: &str, col: &str, fill: f64, al: Al) {
        if s.is_empty() {
            return;
        }
        let r = self.r(x, y, w, h);
        let u = seg_units(s);
        let hh = (r[3] * fill).min(r[2] * 0.80 / u.max(0.5));
        let tw = u * hh;
        let tx = match al {
            Al::C => r[0] + (r[2] - tw) / 2.0,
            Al::L => r[0] + r[2] * 0.06,
            Al::R => r[0] + r[2] - tw - r[2] * 0.06 - SLANT * hh,
        };
        seg_text(&mut self.p, s, tx, r[1] + r[3] / 2.0 - hh / 2.0, hh, col);
    }

    fn box2(&mut self, x: f64, y: f64, w: f64, h: f64, g: &G, radius: f64, edge: Option<String>) {
        let r = self.r(x, y, w, h);
        let e = edge.unwrap_or_else(|| c(92, 96, 112));
        self.p.gbox(r, &g.0, &g.1, false, radius * self.s, &e, self.lw(1.0));
    }
    fn bx(&mut self, x: f64, y: f64, w: f64, h: f64, name: &str, radius: f64) {
        self.box2(x, y, w, h, &grad(name), radius, None);
    }

    fn cell(&mut self, x: f64, y: f64, w: f64, h: f64, s: &str, name: &str, fg: &str, fill: f64) {
        self.bx(x, y, w, h, name, 2.5);
        if s.is_empty() || s == "---" {
            self.digits(x, y, w, h, "---", &dimink(), 0.5, Al::C);
        } else {
            self.digits(x, y, w, h, s, fg, fill, Al::C);
        }
    }
    fn cell_a(&mut self, x: f64, y: f64, w: f64, h: f64, s: &str, name: &str, fg: &str, fill: f64, al: Al) {
        self.bx(x, y, w, h, name, 2.5);
        self.digits(x, y, w, h, s, fg, fill, al);
    }

    fn panel(&mut self, x: f64, y: f64, w: f64, h: f64, title: &str, hot: Option<Hot>) {
        let r = self.r(x, y, w, h);
        self.p.gbox(r, &panel_c(), &panel_c(), false, 3.0 * self.s, &edge_d(), self.lw(1.2));
        self.p.set_pen(&edge_l(), self.lw(1.0));
        self.p.line([r[0] + 3.0, r[1] + 2.0], [r[0] + r[2] - 3.0, r[1] + 2.0]);
        let t = self.r(x + 2.0, y + 2.0, w - 4.0, 16.0);
        self.p.gbox(t, &c(128, 132, 146), &c(84, 88, 102), false, 0.0, "none", 0.0);
        self.text(x, y + 2.0, w, 16.0, title, 11.5, &c(226, 228, 236), Al::C, false);
        if let Some(h) = hot {
            self.hot.push(([x, y, w, 18.0], h));
            self.text(x + w - 60.0, y + 2.0, 56.0, 16.0, "next >", 10.0, &c(200, 204, 214), Al::R, false);
        }
    }

    fn lamp(&mut self, x: f64, y: f64, w: f64, h: f64, s: &str, on: bool, colour: &str) {
        if on {
            self.bx(x, y, w, h, colour, 4.0);
            let o = if colour == "red" { c(90, 0, 0) } else { c(0, 70, 0) };
            self.text_o(x, y, w, h, s, h * 0.42, &white(), Al::C, true, Some(o));
        } else {
            self.box2(x, y, w, h, &g2((196, 198, 206), (150, 152, 162)), 4.0, Some(edge_d()));
            self.tb(x + 1.0, y + 1.0, w, h, s, h * 0.42, &c(226, 228, 236));
            self.tb(x, y, w, h, s, h * 0.42, &c(168, 170, 180));
        }
    }

    fn led(&mut self, x: f64, y: f64, r: f64, colour: &str) {
        let (cx, cy, rr) = (x * self.sx, y * self.sy, r * self.s);
        let base = match colour {
            "green" => (30, 210, 40),
            "red" => (235, 30, 30),
            _ => (190, 192, 198),
        };
        self.p.set_pen(&c(40, 40, 46), self.lw(0.8));
        self.p.set_brush(&c(base.0 / 2, base.1 / 2, base.2 / 2));
        self.p.ellipse([cx, cy], rr, rr);
        self.p.no_pen();
        self.p.set_brush(&c(base.0, base.1, base.2));
        self.p.ellipse([cx - rr * 0.1, cy - rr * 0.1], rr * 0.8, rr * 0.8);
        self.p.set_brush(&c(255, 255, 255));
        self.p.ellipse([cx - rr * 0.35, cy - rr * 0.35], rr * 0.28, rr * 0.28);
    }

    fn wheel(&mut self, x: f64, y: f64, w: f64, h: f64, state: u8) {
        if state > 0 {
            self.box2(x, y, w, h, &pink(), w.min(h) * 0.32, Some(c(90, 0, 90)));
        } else {
            self.box2(x, y, w, h, &g2((214, 214, 216), (176, 176, 180)), w.min(h) * 0.32, Some(c(70, 72, 80)));
        }
    }

    fn dome(&self, rx: f64, ry: f64, rw: f64, rh: f64, top: f64) -> (Vec<Pt>, Rect) {
        let r = self.r(rx, ry, rw, rh);
        let (x0, y0, x1, y1) = (r[0], r[1], r[0] + r[2], r[1] + r[3]);
        let ah = r[3] * top;
        let rad = 14.0 * self.s;
        let cw = r[2];
        let mut v: Vec<Pt> = vec![[x0, y1 - rad], [x0, y0 + ah]];
        let cubic = |v: &mut Vec<Pt>, a: Pt, b: Pt, cc: Pt, d: Pt| {
            for k in 1..=12 {
                let t = k as f64 / 12.0;
                let u = 1.0 - t;
                v.push([u * u * u * a[0] + 3.0 * u * u * t * b[0] + 3.0 * u * t * t * cc[0] + t * t * t * d[0], u * u * u * a[1] + 3.0 * u * u * t * b[1] + 3.0 * u * t * t * cc[1] + t * t * t * d[1]]);
            }
        };
        cubic(&mut v, [x0, y0 + ah], [x0, y0 + ah * 0.05], [x0 + cw * 0.18, y0], [(x0 + x1) / 2.0, y0]);
        cubic(&mut v, [(x0 + x1) / 2.0, y0], [x1 - cw * 0.18, y0], [x1, y0 + ah * 0.05], [x1, y0 + ah]);
        v.push([x1, y1 - rad]);
        v.push([x1 - rad * 0.3, y1 - rad * 0.3]);
        v.push([x1 - rad, y1]);
        v.push([x0 + rad, y1]);
        v.push([x0 + rad * 0.3, y1 - rad * 0.3]);
        (v, r)
    }

    fn grad_poly(&mut self, pts: &[Pt], r: Rect, top: &str, bot: &str, edge: &str, ew: f64) {
        let n = 10;
        let (t, b) = (parse(top), parse(bot));
        let _ = r;
        let ys: Vec<f64> = pts.iter().map(|q| q[1]).collect();
        let (y0, y1) = (ys.iter().cloned().fold(f64::MAX, f64::min), ys.iter().cloned().fold(f64::MIN, f64::max));
        self.p.set_pen("none", 0.0);
        self.p.no_pen();
        for k in 0..n {
            let f = (k as f64 + 0.5) / n as f64;
            let col = c(mix(t.0, b.0, f), mix(t.1, b.1, f), mix(t.2, b.2, f));
            let (ya, yb) = (y0 + (y1 - y0) * k as f64 / n as f64, y0 + (y1 - y0) * (k as f64 + 1.0) / n as f64 + 0.5);
            let clipped = clip_band(pts, ya, yb);
            if clipped.len() >= 3 {
                self.p.set_brush(&col);
                self.p.polygon(&clipped);
            }
        }
        self.p.set_pen(edge, ew);
        let mut closed = pts.to_vec();
        closed.push(pts[0]);
        self.p.path(&closed);
    }

    fn left_title(&self) -> String {
        let name = LEFT_MODULES[self.m.left];
        if name == "Trainer" {
            return if self.m.track == "nurburgring" { "Ring Trainer".into() } else { "Track Trainer".into() };
        }
        name.into()
    }

    fn leftpanel(&mut self, x: f64, y: f64, w: f64, h: f64) {
        if self.m.left == 0 {
            return self.dash(x, y, w, h);
        }
        let t = self.left_title();
        self.panel(x, y, w, h, &t, Some(Hot::NextLeft));
        let (x, y, w, h) = (x + 4.0, y + 20.0, w - 8.0, h - 24.0);
        match self.m.left {
            1 => self.geninfo(x, y, w, h),
            3 => self.gmeter(x, y, w, h),
            5 => self.tyrescope(x, y, w, h),
            6 => self.debugmod(x, y, w, h),
            2 => self.trainer_mod(x, y, w, h),
            _ => self.trackimage(x, y, w, h),
        }
    }

    fn dash(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let t = self.left_title();
        self.panel(x, y, w, h, &t, Some(Hot::NextLeft));
        let (lx, ly, lw, lh) = (x + 8.0, y + 22.0, 372.0, h - 26.0);
        let (bz, br) = self.dome(lx, ly, lw, lh, 0.55);
        self.grad_poly(&bz, br, &c(214, 222, 222), &c(112, 124, 128), &c(60, 66, 70), self.lw(1.5));
        let (sx_, sy_, sw, sh) = (lx + 16.0, ly + 14.0, lw - 32.0, lh - 32.0);
        let st = m.rpm_state();
        let (sc, sr) = self.dome(sx_, sy_, sw, sh, 0.50);
        let (top, bot) = match st {
            None => (c(150, 242, 252), c(96, 214, 236)),
            Some("yellow") => (c(255, 252, 170), c(252, 222, 30)),
            _ => (c(255, 160, 150), c(236, 40, 30)),
        };
        self.grad_poly(&sc, sr, &top, &bot, &c(40, 70, 80), self.lw(1.5));
        let ink_ = c(12, 26, 34);
        let red = if st != Some("red") { c(196, 26, 26) } else { c(90, 0, 0) };
        let rpm = m.g("rpm");
        let gear = m.gd("gear", 0.0);
        self.tb(sx_ + sw / 2.0 - 40.0, sy_ + 6.0, 80.0, 12.0, "RPM", 9.5, &red);
        self.digits(sx_ + sw / 2.0 - 60.0, sy_ + 18.0, 120.0, 30.0, &n0(rpm), &ink_, 0.95, Al::C);
        let g = if fin(gear) { gear.round() as i64 } else { 0 };
        let gs = if g < 0 { "R".to_string() } else if g == 0 { "N".into() } else { g.to_string() };
        self.digits(sx_ + sw / 2.0 - 45.0, sy_ + 52.0, 90.0, 110.0, &gs, &ink_, 0.92, Al::C);
        self.tb(sx_ + 6.0, sy_ + 66.0, 110.0, 14.0, "SPEED", 11.0, &red);
        let spd = m.g("speed");
        let spd = if fin(spd) { spd * 3.6 } else { f64::NAN };
        self.digits(sx_ + 4.0, sy_ + 82.0, 120.0, 52.0, &n0(spd), &ink_, 0.92, Al::C);
        let page = DASH_PAGES[m.dash_page];
        self.hot.push(([sx_ + sw - 134.0, sy_ + 66.0, 130.0, 70.0], Hot::NextPage));
        self.tb(sx_ + sw - 132.0, sy_ + 66.0, 128.0, 14.0, page, 11.0, &red);
        let txt = match page {
            "LAP TIME" => fmt_lap(m.g("laptime")),
            "LAST LAP" => fmt_lap(m.g("lastlap")),
            "BEST LAP" => fmt_lap(m.g("bestlap")),
            "DELTA" => {
                let d = m.g("delta");
                if m.gd("dvalid", 0.0) > 0.5 && fin(d) { format!("{d:+.2}") } else { "--.--".into() }
            }
            _ => num(m.g("fuel"), "{:.1}"),
        };
        self.digits(sx_ + sw - 134.0, sy_ + 82.0, 130.0, 52.0, &txt, &ink_, 0.80, Al::C);
        let mode = if m.ended { "SESSION OVER".to_string() } else { session_name(m).to_uppercase() };
        self.digits(sx_ + sw - 160.0, sy_ + sh - 42.0, 150.0, 26.0, &mode, &ink_, 0.80, Al::R);
        let (bl, ll) = (m.g("bestlap"), m.g("lastlap"));
        if fin(bl) && bl > 0.0 && ll == bl && m.gd("laptime", 99.0) < 8.0 {
            self.digits(sx_ + 14.0, sy_ + sh - 42.0, 150.0, 26.0, "NEW BEST", &ink_, 0.80, Al::L);
        } else if m.gd("ontrack", 1.0) < 0.5 {
            self.digits(sx_ + 14.0, sy_ + sh - 42.0, 150.0, 26.0, "OFF TRACK", &ink_, 0.80, Al::L);
        }
        let pl = self.r(lx + lw / 2.0 - 42.0, ly + lh - 17.0, 84.0, 14.0);
        self.grad_poly(&[[pl[0], pl[1]], [pl[0] + pl[2], pl[1]], [pl[0] + pl[2], pl[1] + pl[3]], [pl[0], pl[1] + pl[3]]], pl, &c(240, 60, 60), &c(170, 10, 10), &white(), self.lw(1.0));
        self.tb(lx + lw / 2.0 - 42.0, ly + lh - 17.0, 84.0, 14.0, "Sim Racing", 10.0, &white());
        let (cx, cw) = (x + 386.0, 78.0);
        self.text(cx, y + 20.0, 62.0, 20.0, "Telemetry\nCSV File", 9.0, &ink(), Al::L, false);
        self.led(cx + 69.0, y + 30.0, 6.0, if m.logging { "red" } else { "off" });
        let dmg = m.car_damage();
        let hl = m.motor_health();
        let items: [(&str, f64, fn(f64) -> &'static str); 2] = [
            ("Car Damage", dmg, |v| if v < 10.0 { "green" } else if v < 50.0 { "yellow" } else { "red" }),
            ("Motor Health", hl, |v| if v > 90.0 { "green" } else if v > 50.0 { "yellow" } else { "red" }),
        ];
        for (k, (title, val, good)) in items.into_iter().enumerate() {
            let yy = y + 42.0 + k as f64 * 62.0;
            self.text(cx - 4.0, yy, cw + 8.0, 15.0, title, 11.0, &ink(), Al::C, false);
            if fin(val) {
                self.cell(cx, yy + 16.0, cw, 40.0, &format!("{val:.0}%"), good(val), &ink(), 0.62);
            } else {
                self.cell(cx, yy + 16.0, cw, 40.0, "---", "grey", &ink(), 0.62);
            }
        }
        let eng_bad = m.gd("watert", 0.0) > 105.0 || (m.gd("rpm", 0.0) > 600.0 && m.gd("oilp", 9.0) < 1.0) || m.motor_health() < 50.0;
        let lwt = m.laps_with_tank();
        let fuel_bad = (fin(lwt) && lwt < 1.5) || m.gd("fuel", 99.0) < 3.0;
        self.lamp(cx, y + 170.0, cw, 34.0, "MOTOR", eng_bad, "red");
        self.lamp(cx, y + 208.0, cw, 34.0, "FUEL", fuel_bad, "red");
    }
}

fn parse(col: &str) -> (u8, u8, u8) {
    let v = |i: usize| u8::from_str_radix(col.get(1 + 2 * i..3 + 2 * i).unwrap_or("00"), 16).unwrap_or(0);
    (v(0), v(1), v(2))
}
fn mix(a: u8, b: u8, f: f64) -> u8 {
    (a as f64 + (b as f64 - a as f64) * f).round() as u8
}

fn clip_band(pts: &[Pt], ya: f64, yb: f64) -> Vec<Pt> {
    let clip = |poly: Vec<Pt>, keep: &dyn Fn(f64) -> bool, edge: f64| -> Vec<Pt> {
        let mut out = vec![];
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            let (ka, kb) = (keep(a[1]), keep(b[1]));
            if ka != kb {
                let t = (edge - a[1]) / (b[1] - a[1]);
                out.push([a[0] + t * (b[0] - a[0]), edge]);
            }
            if kb {
                out.push(b);
            }
        }
        out
    };
    let p = clip(pts.to_vec(), &|y| y >= ya, ya);
    if p.is_empty() {
        return p;
    }
    clip(p, &|y| y <= yb, yb)
}

include!("dashview_modules.rs");
