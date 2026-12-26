// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::hud::{grow, lapfmt, fmt2, overlaps, Canvas, Font, Hud, Rect, Rgb};

#[derive(Clone, Copy, Debug)]
pub struct Layout { pub circ: [f32; 4], pub pos: [f32; 4], pub tach: [f32; 4], pub mirror: [f32; 4], pub mid: [f32; 4], pub timing: [f32; 4], pub map: [f32; 4] }

pub fn layout(w: f32, bh: f32) -> Layout { layout_k(w, bh, 1.0) }

pub fn layout_k(w: f32, bh: f32, k: f32) -> Layout {
    if k > 1.0 && !crate::gfx::julia_narrow() {
        let mut kw = k;
        while kw > 1.0 {
            let l = layout_at(w, bh, 0.0, kw);
            if l.mirror[2] >= 2.0 * l.mirror[3] { return l; }
            kw = (kw - 0.05).max(1.0);
        }
    }
    layout_1(w, bh)
}

fn layout_1(w: f32, bh: f32) -> Layout {
    let full = layout_at(w, bh, 0.0, 1.0);
    if crate::gfx::julia_narrow() || full.mirror[2] >= 2.0 * full.mirror[3] { return full; }
    let mut k = 1.0f32;
    while k > 0.5 {
        k -= 0.01;
        let l = layout_at(w, (bh * k).round(), ((bh - (bh * k).round()) / 2.0).round(), 1.0);
        if l.mirror[2] >= 2.0 * l.mirror[3] { return l; }
    }
    layout_at(w, (bh * k).round(), ((bh - (bh * k).round()) / 2.0).round(), 1.0)
}

fn layout_at(w: f32, bh: f32, dy: f32, kw: f32) -> Layout {
    let l = layout_raw(w, bh, kw);
    let m = |r: [f32; 4]| [r[0], r[1] + dy, r[2], r[3]];
    Layout { circ: m(l.circ), pos: m(l.pos), tach: m(l.tach), mirror: m(l.mirror), mid: m(l.mid), timing: m(l.timing), map: m(l.map) }
}

fn layout_raw(w: f32, bh: f32, kw: f32) -> Layout {
    let pad = 8.0f32; let h = bh - 2.0 * pad;
    let circ = [pad, pad, h, h];
    let pos = [circ[0] + circ[2] + pad, pad, (0.55 * h * kw).round(), h];
    let tach = [pos[0] + pos[2] + pad, pad, (0.80 * h * kw).round().min(h.round()), h];
    let mw = (1.35 * h).min(0.26 * w); let map = [w - pad - mw, pad, mw, h];
    let tw = (1.05 * h * kw).round(); let timing = [map[0] - pad - tw, pad, tw, h];
    let x0 = tach[0] + tach[2] + 2.0 * pad; let x1 = timing[0] - 2.0 * pad;
    let rowh = 44.0f32.max((0.20 * bh).round()); let mirh = bh - 3.0 * pad - rowh;
    Layout { circ, pos, tach, mirror: [x0, pad, x1 - x0, mirh], mid: [x0, 2.0 * pad + mirh, x1 - x0, rowh], timing, map }
}

impl Canvas {
    pub fn tri(&mut self, p: [(f32, f32); 3], c: Rgb) {
        let [(x0, y0), (x1, y1), (x2, y2)] = p;
        let a = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0);
        if a.abs() < 1e-9 { return; }
        let s = if a > 0.0 { 1.0 } else { -1.0 };
        let [cx0, cy0, cx1, cy1] = self.clip;
        let bx0 = ((x0.min(x1).min(x2) - 0.5).ceil().max(cx0.ceil())).max(0.0) as usize; let bx1 = ((x0.max(x1).max(x2) - 0.5).floor() + 1.0).min(cx1.floor()).min(self.w as f32).max(0.0) as usize;
        let by0 = ((y0.min(y1).min(y2) - 0.5).ceil().max(cy0.ceil())).max(0.0) as usize; let by1 = ((y0.max(y1).max(y2) - 0.5).floor() + 1.0).min(cy1.floor()).min(self.h as f32).max(0.0) as usize;
        for y in by0..by1 {
            let py = y as f32 + 0.5;
            for x in bx0..bx1 {
                let px = x as f32 + 0.5;
                let e0 = s * ((x1 - x0) * (py - y0) - (y1 - y0) * (px - x0));
                let e1 = s * ((x2 - x1) * (py - y1) - (y2 - y1) * (px - x1));
                let e2 = s * ((x0 - x2) * (py - y2) - (y0 - y2) * (px - x2));
                if e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0 { self.blend(x, y, c, 1.0, 1.0); }
            }
        }
    }
    pub fn cquad(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb) { self.tri([(x, y), (x + w, y), (x + w, y + h)], c); self.tri([(x, y), (x + w, y + h), (x, y + h)], c); }
    pub fn disc(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, seg: usize) {
        for i in 0..seg {
            let (a0, a1) = (std::f32::consts::TAU * i as f32 / seg as f32, std::f32::consts::TAU * (i + 1) as f32 / seg as f32);
            self.tri([(cx, cy), (cx + r * a0.cos(), cy + r * a0.sin()), (cx + r * a1.cos(), cy + r * a1.sin())], c);
        }
    }
    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, t: f32, c: Rgb) {
        let (dx, dy) = (x2 - x1, y2 - y1); let len = dx.hypot(dy);
        if len < 1e-3 { return; }
        let (px, py) = (-dy / len * t / 2.0, dx / len * t / 2.0);
        self.tri([(x1 + px, y1 + py), (x2 + px, y2 + py), (x2 - px, y2 - py)], c);
        self.tri([(x1 + px, y1 + py), (x2 - px, y2 - py), (x1 - px, y1 - py)], c);
    }
    pub fn ring(&mut self, cx: f32, cy: f32, r: f32, t: f32, c: Rgb, seg: usize) {
        let (mut px, mut py) = (cx + r, cy);
        for i in 1..=seg {
            let a = std::f32::consts::TAU * i as f32 / seg as f32; let (qx, qy) = (cx + r * a.cos(), cy + r * a.sin());
            self.line(px, py, qx, qy, t, c); px = qx; py = qy;
        }
    }
    pub fn polyline(&mut self, xs: &[f32], ys: &[f32], w: f32, c: Rgb) {
        let n = xs.len(); let h = w / 2.0;
        for i in 0..n {
            let j = if i + 1 == n { 0 } else { i + 1 };
            let (dx, dy) = (xs[j] - xs[i], ys[j] - ys[i]); let l = dx.hypot(dy);
            if l < 1e-6 { continue; }
            let (nx, ny) = (-dy / l * h, dx / l * h);
            self.tri([(xs[i] + nx, ys[i] + ny), (xs[j] + nx, ys[j] + ny), (xs[j] - nx, ys[j] - ny)], c);
            self.tri([(xs[i] + nx, ys[i] + ny), (xs[j] - nx, ys[j] - ny), (xs[i] - nx, ys[i] - ny)], c);
            self.disc(xs[j], ys[j], h, c, 8);
        }
    }
    fn text_w(&self, f: &Font, s: &str, scale: f32) -> f32 { let _ = self; f.width(s) * scale }
}

const GRIP_REF: f64 = 1.38;

pub fn traction(c: &mut Canvas, cx: f32, cy: f32, base_r: f32, tc: [f64; 3], ring: Rgb, ringw: f32) {
    let (long, lat, grip) = (tc[0], tc[1], tc[2].max(1e-3));
    let s = base_r as f64 / GRIP_REF;
    let r = (grip * s).clamp(base_r as f64 * 0.45, base_r as f64 * 1.7);
    let util = long.hypot(lat) / grip;
    let col = if util < 0.7 { (0.40, 0.80, 0.40) } else if util < 0.95 { (0.92, 0.80, 0.32) } else { (0.95, 0.32, 0.28) };
    c.disc(cx, cy, r as f32, (0.09, 0.10, 0.13), 26);
    c.ring(cx, cy, r as f32, ringw, ring, 22);
    let (mut dx, mut dy) = (-lat * s, -long * s);
    let m = dx.hypot(dy); let cap = r * 1.5;
    if m > cap { dx *= cap / m; dy *= cap / m; }
    c.cquad(cx + dx as f32 - 4.0, cy + dy as f32 - 4.0, 8.0, 8.0, col);
}

pub const TYRE_COLD: Rgb = (0.27, 0.34, 0.43);
pub const TYRE_OK: Rgb = (0.35, 0.43, 0.28);
pub const TYRE_HOT: Rgb = (0.37, 0.24, 0.21);
pub const TYRE_UNKNOWN: Rgb = (0.23, 0.23, 0.24);

pub fn tyre_rings() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var("RACER_TYRE_RINGS").is_ok_and(|v| v == "1")) }

pub const PATCH_DEFAULT: [[f64; 2]; 2] = [[0.22, 0.173], [0.28, 0.180]];
const PATCH_PX_PER_M: f32 = 2.6;
pub const PATCH_K_MIN: f64 = 0.04;
pub const PATCH_K_MAX: f64 = 2.5;
pub fn patch_scale(k: Option<f64>) -> (f32, f32) {
    let k = k.filter(|k| k.is_finite()).map_or(1.0, |k| k.clamp(PATCH_K_MIN, PATCH_K_MAX));
    (k.powf(0.25) as f32, k.powf(0.75) as f32)
}

pub fn tyre_line(state: Option<i8>, lw: f32) -> f32 {
    match state { Some(-1) => (0.65 * lw).max(1.5), Some(0) => lw, Some(1) => 1.6 * lw, _ => (0.6 * lw).max(1.5) }
}

pub fn tyre_boxes(circ: [f32; 4], patch: Option<[[f64; 2]; 2]>, patch_k: Option<[f64; 4]>) -> ([[f32; 4]; 4], f32) {
    let [x0, y0, cw, _] = circ; let cell = cw / 2.0;
    let p = patch.filter(|p| p.iter().flatten().all(|v| v.is_finite())).unwrap_or(PATCH_DEFAULT);
    let k = PATCH_PX_PER_M * cell;
    let lw = (0.038 * cell).clamp(2.0, 5.0);
    let min = 2.0 * 1.6 * lw + 4.0;
    let mut i = 0;
    let b = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(ix, iy)| {
        let [pw, pl] = p[iy].map(|v| v.clamp(0.08, 0.36) as f32);
        let (sw, sl) = patch_scale(patch_k.map(|k| k[i])); i += 1;
        let (tw, th) = ((pw * sw * k).round().max(min), (pl * sl * k).round().max(min));
        let (cx, cy) = (x0 + (ix as f32 + 0.5) * cell, y0 + (iy as f32 + 0.5) * cell);
        [(cx - tw / 2.0).round(), (cy - th / 2.0).round(), tw, th]
    });
    (b, lw)
}

fn ellipse_path(cx: f32, cy: f32, rx: f32, ry: f32) -> (Vec<f32>, Vec<f32>) {
    let n = 72; let (rx, ry) = (rx.max(0.5), ry.max(0.5));
    (0..n).map(|k| { let a = (k as f32 / n as f32) * std::f32::consts::TAU; (cx + rx * a.cos(), cy + ry * a.sin()) }).unzip()
}

pub fn tyre_outline(c: &mut Canvas, b: [f32; 4], lw: f32, state: Option<i8>, tc: [f64; 3]) {
    let col = match state { Some(-1) => TYRE_COLD, Some(0) => TYRE_OK, Some(1) => TYRE_HOT, _ => TYRE_UNKNOWN };
    let w = tyre_line(state, lw);
    let (cx, cy) = (b[0] + b[2] / 2.0, b[1] + b[3] / 2.0);
    let (xs, ys) = ellipse_path(cx, cy, b[2] / 2.0 - w / 2.0, b[3] / 2.0 - w / 2.0);
    c.polyline(&xs, &ys, w, col);
    let grip = tc[2];
    if grip > 0.0 && grip.is_finite() {
        let (mut ux, mut uy) = (-tc[1] / grip, -tc[0] / grip); let m = ux.hypot(uy);
        if m > 1.3 { ux *= 1.3 / m; uy *= 1.3 / m; }
        let ds = (0.16 * b[2].min(b[3])).clamp(4.0, 10.0);
        c.cquad(cx + ux as f32 * (b[2] / 2.0 - w) - ds / 2.0, cy + uy as f32 * (b[3] / 2.0 - w) - ds / 2.0, ds, ds, (0.92, 0.92, 0.92));
    }
}

pub fn tyres(c: &mut Canvas, circ: [f32; 4], h: &Hud) {
    let (b, lw) = tyre_boxes(circ, h.patch, h.patch_k); let g = (0.22, 0.22, 0.25); let t = (0.6 * lw).max(1.5);
    let mid = |k: usize| b[k][1] + b[k][3] / 2.0;
    for (l, r) in [(0, 1), (2, 3)] { c.line(b[l][0] + b[l][2], mid(l), b[r][0], mid(r), t, g); }
    let sx = circ[0] + circ[2] / 2.0; c.line(sx, mid(0), sx, mid(2), t, g);
    for i in 0..4 { tyre_outline(c, b[i], lw, h.tyre.map(|s| s[i]), h.tc[i]); }
}

const GAUGE_YEL: Rgb = (1.0, 0.86, 0.10);
const GAUGE_GRN: Rgb = (0.25, 0.90, 0.30);

pub fn tach(c: &mut Canvas, f: &Font, b: [f32; 4], h: &Hud) {
    let [x, y, w, hh] = b; let r = w.min(hh) / 2.0; let (cx, cy) = (x + w / 2.0, y + hh / 2.0);
    c.disc(cx, cy, r, (0.62, 0.63, 0.66), 40);
    c.disc(cx, cy, 0.93 * r, (0.30, 0.31, 0.33), 40);
    c.disc(cx, cy, 0.88 * r, (0.07, 0.07, 0.08), 40);
    let a0 = 215.0f32.to_radians(); let sweep = 250.0f32.to_radians();
    let kr = (h.revlim / crate::hud::REV_LIMIT).max(0.1);
    let rmax = 1000.0 * (10.0 * kr - 1e-6).ceil(); let rred = 500.0 * (18.0 * kr).round_ties_even();
    let ang = |rpm: f64| a0 - sweep * (rpm / rmax).clamp(0.0, 1.0) as f32;
    for k in 0..=((rmax / 500.0).round() as i64) {
        let rpm = 500.0 * k as f64; let a = ang(rpm); let major = k % 2 == 0; let r0 = if major { 0.66 * r } else { 0.73 * r };
        let col = if rpm >= rred { (0.92, 0.12, 0.10) } else { (0.92, 0.92, 0.92) };
        c.line(cx + r0 * a.cos(), cy - r0 * a.sin(), cx + 0.84 * r * a.cos(), cy - 0.84 * r * a.sin(), if major { 2.6 } else { 1.4 }, col);
    }
    let a = ang(h.rpm);
    c.line(cx - 0.10 * r * a.cos(), cy + 0.10 * r * a.sin(), cx + 0.80 * r * a.cos(), cy - 0.80 * r * a.sin(), 3.0, (0.95, 0.95, 0.95));
    c.disc(cx, cy, 0.07 * r, (0.55, 0.55, 0.58), 26);
    let t = tach_texts(f, b, h);
    if let Some((lx, ly, lr)) = t.lamp {
        let col = BRAKE_LAMP_COL[h.lamp as usize - 1];
        c.disc(lx, ly, lr, (0.20, 0.20, 0.22), 20);
        c.disc(lx, ly, 0.095 * r, col, 20);
        if let Some((x, y, sc, s)) = &t.pct { c.text(f, *x, *y, s, col, *sc); }
    }
    let (gs, (gx, gy, gsc)) = (&t.gear.3, (t.gear.0, t.gear.1, t.gear.2));
    c.cquad(gx - 4.0, gy - 2.0, c.text_w(f, gs, gsc) + 8.0, gsc * f.lineh + 2.0, (0.16, 0.15, 0.10));
    c.text(f, gx, gy, gs, GAUGE_YEL, gsc);
    let rl = "RPM"; c.text(f, t.rpm.0, t.rpm.1, rl, (0.70, 0.70, 0.72), t.rpm.2);
    c.text(f, t.mode.0, t.mode.1, &t.mode.3, if !h.manual { (1.0, 0.55, 0.15) } else { (0.70, 0.70, 0.72) }, t.mode.2);
    c.text(f, t.temp.0, t.temp.1, &t.temp.3, GAUGE_GRN, t.temp.2);
    c.text(f, t.speed.0, t.speed.1, &t.speed.3, GAUGE_YEL, t.speed.2);
    c.text(f, t.kph.0, t.kph.1, &t.kph.3, GAUGE_YEL, t.kph.2);
}

pub type DialText = (f32, f32, f32, String);

pub struct TachTexts { pub rpm: DialText, pub gear: DialText, pub mode: DialText, pub temp: DialText, pub speed: DialText, pub kph: DialText, pub pct: Option<DialText>, pub lamp: Option<(f32, f32, f32)>, pub rects: Vec<(&'static str, Rect)> }

pub fn tach_texts(f: &Font, b: [f32; 4], h: &Hud) -> TachTexts {
    let k = h.tk();
    let r = b[2].min(b[3]) / 2.0;
    if k <= 1.0 { return tach_texts_at(f, b, h, r / 80.0 * k); }
    let ts1 = r.min((0.80 * b[3]).round() / 2.0) / 80.0;
    let dial = [b[0] + b[2] / 2.0 - 0.88 * r, b[1] + b[3] / 2.0 - 0.88 * r, 1.76 * r, 1.76 * r];
    let fits = |t: &TachTexts| t.rects.iter().enumerate().all(|(i, (_, a))| inside(*a, dial) && t.rects[i + 1..].iter().all(|(_, b)| !overlaps(*a, *b)));
    let mut kk = k;
    while kk > 1.0 {
        let t = tach_texts_at(f, b, h, ts1 * kk);
        if fits(&t) { return t; }
        kk = (kk - 0.05).max(1.0);
    }
    tach_texts_at(f, b, h, ts1)
}

fn inside(r: Rect, o: Rect) -> bool { r[0] >= o[0] - 0.5 && r[1] >= o[1] - 0.5 && r[0] + r[2] <= o[0] + o[2] + 0.5 && r[1] + r[3] <= o[1] + o[3] + 0.5 }

fn tach_texts_at(f: &Font, b: [f32; 4], h: &Hud, ts: f32) -> TachTexts {
    let [x, y, w, hh] = b; let r = w.min(hh) / 2.0; let (cx, cy) = (x + w / 2.0, y + hh / 2.0);
    let tw_ = |s: &str, sc: f32| f.width(s) * sc;
    let rect = |t: &DialText| -> Rect { [t.0, t.1, tw_(&t.3, t.2), t.2 * f.lineh] };
    let on = (1..=3).contains(&h.lamp);
    let la = (h.lamp_at.0 as f32).to_radians(); let (lx, ly) = (cx + h.lamp_at.1 as f32 * r * la.sin(), cy - h.lamp_at.1 as f32 * r * la.cos()); let lr = 0.12 * r;
    let lamp_r: Rect = [lx - lr, ly - lr, 2.0 * lr, 2.0 * lr];
    let (rpm_r, hub_r): (Rect, Rect) = ([cx - tw_("RPM", 0.55 * ts) / 2.0, cy - 0.22 * r, tw_("RPM", 0.55 * ts), 0.55 * ts * f.lineh], [cx - 0.07 * r, cy - 0.07 * r, 0.14 * r, 0.14 * r]);
    let pct: Option<DialText> = (on && h.brkpct >= 0).then(|| {
        let s = format!("{}%", h.brkpct); let sc = 0.5 * ts; let (bw, ph) = (tw_(&s, sc), sc * f.lineh);
        let c = [(lx - bw / 2.0, ly + lr + 1.0), (lx + lr + 2.0, ly - ph / 2.0), (lx - lr - 2.0 - bw, ly - ph / 2.0), (lx - bw / 2.0, ly - lr - 1.0 - ph)];
        let (x, y) = c.iter().copied().find(|&(x, y)| { let q = [x, y, bw, ph]; !overlaps(q, rpm_r) && !overlaps(q, hub_r) }).unwrap_or(c[0]);
        (x, y, sc, s)
    });
    let hits_lamp = |q: Rect| on && overlaps(q, lamp_r);
    let hits = |q: Rect, p: &Option<DialText>| hits_lamp(q) || p.as_ref().is_some_and(|p| overlaps(q, rect(p)));
    let gs = if h.gear == 0 { "N".to_string() } else if h.gear < 0 { "R".to_string() } else { h.gear.to_string() };
    let gsc = 1.1 * ts; let gw = tw_(&gs, gsc);
    let mut gx = cx - gw / 2.0;
    if hits([gx - 4.0, cy - 0.62 * r - 2.0, gw + 8.0, gsc * f.lineh + 2.0], &pct) { gx -= 0.32 * r; }
    let gear: DialText = (gx, cy - 0.62 * r, gsc, gs);
    let sp = format!("{}", h.kmh.round_ties_even() as i64);
    let speed_at = |sy: f32, ss: f32| -> (DialText, DialText) {
        let (sw, kw) = (tw_(&sp, 1.15 * ts * ss), tw_(" KPH", 0.75 * ts * ss));
        ((cx - (sw + kw) / 2.0, sy, 1.15 * ts * ss, sp.clone()), (cx - (sw + kw) / 2.0 + sw, sy + 0.3 * ts * ss * f.lineh, 0.75 * ts * ss, " KPH".to_string()))
    };
    let srect = |sk: &(DialText, DialText)| -> Rect { let (a, k) = (rect(&sk.0), rect(&sk.1)); [a[0], a[1], k[0] + k[2] - a[0], (k[1] + k[3]).max(a[1] + a[3]) - a[1]] };
    let place = |sy: f32, ss: f32| -> ((DialText, DialText), Option<DialText>) {
        let sk = speed_at(sy, ss); let mut p = pct.clone();
        if let Some(q) = p.as_mut().filter(|q| overlaps(srect(&sk), rect(q))) { q.0 = lx + lr + 2.0; q.1 = ly - q.2 * f.lineh / 2.0; }
        (sk, p)
    };
    let base = if hits(srect(&speed_at(cy + 0.50 * r, 1.0)), &pct) { place(cy + 0.58 * r, 0.85) } else { place(cy + 0.50 * r, 1.0) };
    let mode = if h.manual { "MAN" } else { "AUTO" }.to_string();
    let (wc, oc) = h.engine_c();
    let tl = format!("{}/{}C", wc.round_ties_even() as i64, oc.round_ties_even() as i64);
    let (msc, tsc) = (0.7 * ts, 0.7 * ts);
    let (mw, tw, th) = (tw_(&mode, msc), tw_(&tl, tsc), tsc * f.lineh);
    let row = |my: f32, ty: f32, tx: f32| -> (DialText, DialText) { ((cx - 0.05 * r - mw, my, msc, mode.clone()), (tx, ty, tsc, tl.clone())) };
    let free = |m: &(DialText, DialText), sk: &(DialText, DialText), p: &Option<DialText>| !overlaps(rect(&m.0), rect(&m.1)) && !hits(srect(sk), p)
        && [rect(&m.0), rect(&m.1)].iter().all(|q| !hits(*q, p) && !overlaps(*q, srect(sk)) && !overlaps(*q, rpm_r) && !overlaps(*q, hub_r));
    let raised = ly - lr - th - 1.0;
    let cands = [
        row(cy + 0.20 * r, cy + 0.20 * r, cx + 0.05 * r),
        row(raised, raised, cx + 0.05 * r),
        row(cy + 0.20 * r, cy + 0.20 * r + th, (cx - 0.14 * r - tw).max(cx - 0.46 * r)),
        row(raised, cy + 0.20 * r, cx - 0.05 * r - mw),
    ];
    let low = place(cy + 0.60 * r, 0.85);
    let (pick, (sk, pct)) = cands.iter().map(|m| (m, &base)).chain([(&cands[2], &low)]).find(|(m, (sk, p))| free(m, sk, p))
        .map_or((cands[2].clone(), low.clone()), |(m, b)| (m.clone(), b.clone()));
    let mut rects = vec![("gear", [gear.0 - 4.0, gear.1 - 2.0, tw_(&gear.3, gear.2) + 8.0, gear.2 * f.lineh + 2.0]), ("mode", rect(&pick.0)), ("temp", rect(&pick.1)), ("speed", srect(&sk)), ("rpm", rpm_r)];
    if on { rects.push(("lamp", lamp_r)); }
    if let Some(p) = &pct { rects.push(("pct", rect(p))); }
    TachTexts { rpm: (rpm_r[0], rpm_r[1], 0.55 * ts, "RPM".to_string()), gear, mode: pick.0, temp: pick.1, speed: sk.0, kph: sk.1, pct, lamp: on.then_some((lx, ly, lr)), rects }
}

pub const BRAKE_LAMP_COL: [Rgb; 3] = [(0.345, 0.788, 0.216), (0.969, 0.988, 0.075), (0.961, 0.196, 0.255)];

pub fn lamp_at(fold: &str) -> (f64, f64) {
    let a = (45.0, 0.51);
    if std::env::var("JM_BANDLAMP_AT").map_or(false, |v| v == "0") { return a; }
    match (crate::teamcockpit::tach_spec(fold, true), crate::teamcockpit::lamp_spec(fold)) {
        (Some(t), Some(l)) => {
            let (du, dv) = (l.1 .0 as f64 - t.1 .0 as f64, l.1 .1 as f64 - t.1 .1 as f64);
            (du.atan2(-dv).to_degrees().rem_euclid(360.0), du.hypot(dv) / t.2 as f64)
        }
        _ => a,
    }
}

pub fn rows_fit(f: &Font, b: [f32; 4], rows: &[(&str, String)]) -> f32 {
    let lw = rows.iter().map(|r| f.width(r.0)).fold(0.0, f32::max); let vw = rows.iter().map(|r| f.width(&r.1)).fold(0.0, f32::max);
    ((b[2] - 22.0) / (lw + vw).max(1.0)).min((b[3] - 4.0) / (rows.len().max(1) as f32 * f.lineh))
}

pub fn rows(c: &mut Canvas, f: &Font, b: [f32; 4], rows: &[(&str, String)], scale: f32) {
    let [x, y, w, h] = b;
    c.cquad(x, y, w, h, (0.10, 0.10, 0.12));
    let lh = scale * f.lineh; let y0 = y + (h - rows.len() as f32 * lh) / 2.0;
    let lw = rows.iter().map(|r| f.width(r.0) * scale).fold(0.0, f32::max);
    for (k, (lab, val)) in rows.iter().enumerate() {
        let yy = y0 + k as f32 * lh;
        if !lab.is_empty() { c.text(f, x + 8.0 + lw - f.width(lab) * scale, yy, lab, GAUGE_YEL, scale); }
        c.text(f, x + 14.0 + lw, yy, val, GAUGE_YEL, scale);
    }
}

pub fn label_text(h: &Hud) -> Option<String> {
    let t = h.follow.as_ref().map_or(h.label.trim(), |f| f.0.trim());
    (!t.is_empty()).then(|| match t.split_once(": ") { Some((n, car)) => format!("{} {}", n.trim(), car.trim()), None => t.to_string() })
}

pub fn timing_texts(f: &Font, b: [f32; 4], h: &Hud, rows: &[(&str, String)]) -> Vec<(String, Rect, f32)> {
    let [x, y, w, bh] = b;
    let scale = timing_scale(f, b, h, rows);
    let lh = scale * f.lineh;
    let lab = label_text(h);
    let n = rows.len() + lab.is_some() as usize;
    let mut yy = y + (bh - n as f32 * lh) / 2.0;
    let mut out = Vec::new();
    if let Some(t) = lab {
        let sc = scale.min((w - 16.0) / f.width(&t).max(1.0));
        let tw = f.width(&t) * sc;
        out.push((t, [x + (w - tw) / 2.0, yy + (lh - sc * f.lineh) / 2.0, tw, sc * f.lineh], sc));
        yy += lh;
    }
    let lw = rows.iter().map(|r| f.width(r.0) * scale).fold(0.0, f32::max);
    for (lab, val) in rows {
        let tx = if lab.is_empty() { x + 14.0 + lw } else { x + 8.0 + lw - f.width(lab) * scale };
        let tw = x + 14.0 + lw + f.width(val) * scale - tx;
        out.push((format!("{lab} {val}"), [tx, yy, tw, lh], scale));
        yy += lh;
    }
    out
}

pub fn timing_scale(f: &Font, b: [f32; 4], h: &Hud, rows: &[(&str, String)]) -> f32 {
    let base = 0.95 * text_scale(b[3]);
    let n = rows.len() + label_text(h).is_some() as usize;
    let fit = rows_fit(f, b, rows).min((b[3] - 4.0) / (n.max(1) as f32 * f.lineh));
    grow(base, h.tk(), fit)
}

pub fn label_rgb(h: &Hud) -> Rgb { match &h.follow { Some(f) => f.1, None => h.label_rgb }.unwrap_or((0.95, 0.95, 0.95)) }

fn timing(c: &mut Canvas, f: &Font, b: [f32; 4], h: &Hud, rows: &[(&str, String)]) {
    let [x, y, w, bh] = b;
    c.cquad(x, y, w, bh, (0.10, 0.10, 0.12));
    let scale = timing_scale(f, b, h, rows);
    let lw = rows.iter().map(|r| f.width(r.0) * scale).fold(0.0, f32::max);
    let lines = timing_texts(f, b, h, rows);
    let skip = lines.len() - rows.len();
    if skip == 1 { let (t, r, sc) = &lines[0]; c.text(f, r[0], r[1], t, label_rgb(h), *sc); }
    for ((lab, val), (_, r, _)) in rows.iter().zip(&lines[skip..]) {
        if !lab.is_empty() { c.text(f, x + 8.0 + lw - f.width(lab) * scale, r[1], lab, GAUGE_YEL, scale); }
        c.text(f, x + 14.0 + lw, r[1], val, GAUGE_YEL, scale);
    }
}

pub fn fmt_lapg(t: f64) -> String {
    if !(t.is_finite() && t > 0.0) { return "--:--.---".into(); }
    let mut m = (t / 60.0).floor() as i64; let mut ms = (1000.0 * (t - 60.0 * m as f64)).round_ties_even() as i64;
    if ms == 60_000 { m += 1; ms = 0; }
    format!("{}:{:02}.{:03}", m, ms / 1000, ms % 1000)
}
pub fn fmt_split(t: f64) -> String {
    if !t.is_finite() { return "--.---".into(); }
    let ms = (1000.0 * t.abs()).round_ties_even() as i64;
    format!("{}{}.{:03}", if t < 0.0 { "-" } else { "+" }, ms / 1000, ms % 1000)
}
fn text_scale(h: f32) -> f32 { h / 200.0 }

const NUM_SC: f32 = 1.6;
const SECD_RANGE: f64 = 1.0;

#[derive(Clone, Debug, Default)]
pub struct SecDelta { base: f64, last: f64, laps: i64, on: bool }
impl SecDelta {
    pub fn reset(&mut self) -> f64 { self.on = false; f64::NAN }
    pub fn step(&mut self, delta: f64, dvalid: bool, laps: i64) -> f64 {
        if !dvalid { self.on = false; return f64::NAN; }
        if !self.on { self.base = delta; self.on = true; }
        else if laps != self.laps { self.base = delta - (self.last - self.base); }
        self.last = delta; self.laps = laps;
        delta - self.base
    }
}

fn delta_bar(c: &mut Canvas, f: &Font, cx: f32, y: f32, w: f32, h: f32, d: f64) {
    c.cquad(cx - w / 2.0, y, w, h, (0.16, 0.16, 0.18));
    let fl = ((d.abs() / SECD_RANGE).clamp(0.0, 1.0) as f32) * (w / 2.0);
    if d > 0.0 { c.cquad(cx - fl, y, fl, h, (0.86, 0.12, 0.10)); } else if d < 0.0 { c.cquad(cx, y, fl, h, (0.15, 0.78, 0.22)); }
    c.cquad(cx - 1.0, y - 2.0, 2.0, h + 4.0, (0.9, 0.9, 0.9));
    let msg = format!("{}{}", if d >= 0.0 { "+" } else { "-" }, fmt2(d.abs()));
    c.text(f, cx + w / 2.0 + 8.0, y + (h - NUM_SC * f.lineh) / 2.0, &msg, if d > 0.0 { (1.0, 0.45, 0.40) } else { (0.45, 1.0, 0.45) }, NUM_SC);
}

pub const MAP_SPAN: f64 = 2600.0;
pub const MAP_SPANS: [f64; 3] = [MAP_SPAN, 1000.0, 350.0];
#[derive(Clone, Debug)]
pub struct TrackMap { pub ux: Vec<f64>, pub uy: Vec<f64>, c: f64, s: f64, cx: f64, cz: f64, lo: f64, wl: f64, pub sc: f64, pub aspect: f64, pub start: (f64, f64) }

impl TrackMap {
    pub fn build(xs: &[f64], zs: &[f64]) -> Option<TrackMap> {
        let n = xs.len(); if n < 10 || zs.len() != n { return None; }
        let m = n.min(360);
        let mut idx: Vec<usize> = (0..m).map(|i| if m == 1 { 0 } else { (1.0 + (n as f64 - 1.0) * i as f64 / (m as f64 - 1.0)).round() as usize - 1 }).collect();
        idx.dedup();
        let x: Vec<f64> = idx.iter().map(|&i| xs[i]).collect(); let z: Vec<f64> = idx.iter().map(|&i| zs[i]).collect();
        let k = x.len() as f64; let (mx, mz) = (x.iter().sum::<f64>() / k, z.iter().sum::<f64>() / k);
        let sxx: f64 = x.iter().map(|v| (v - mx).powi(2)).sum(); let szz: f64 = z.iter().map(|v| (v - mz).powi(2)).sum();
        let sxz: f64 = x.iter().zip(&z).map(|(a, b)| (a - mx) * (b - mz)).sum();
        let th = 0.5 * (2.0 * sxz).atan2(sxx - szz); let (c, s) = (th.cos(), th.sin());
        let u: Vec<f64> = x.iter().zip(&z).map(|(a, b)| (a - mx) * c + (b - mz) * s).collect();
        let w: Vec<f64> = x.iter().zip(&z).map(|(a, b)| (a - mx) * s - (b - mz) * c).collect();
        let (lo, hi) = (u.iter().cloned().fold(f64::INFINITY, f64::min), u.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
        let (wl, wh) = (w.iter().cloned().fold(f64::INFINITY, f64::min), w.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
        Some(TrackMap { ux: u.iter().map(|v| (v - lo) / (hi - lo)).collect(), uy: w.iter().map(|v| (v - wl) / (hi - lo)).collect(), c, s, cx: mx, cz: mz, lo, wl,
                        sc: hi - lo, aspect: (hi - lo) / (wh - wl).max(1e-6), start: (xs[0], zs[0]) })
    }
    fn pt(&self, x: f64, z: f64) -> (f64, f64) {
        let u = (x - self.cx) * self.c + (z - self.cz) * self.s; let w = (x - self.cx) * self.s - (z - self.cz) * self.c;
        ((u - self.lo) / self.sc, (w - self.wl) / self.sc)
    }
}

pub fn map(c: &mut Canvas, m: &TrackMap, b: [f32; 4], cars: &[(i64, f64, f64)], you: (f64, f64), zoom: u8) {
    let [bx, by, bw, bh] = b; let (bwd, bhd) = (bw as f64, bh as f64);
    let ppm = bwd / MAP_SPANS[(zoom as usize).min(2)]; let (tw, th) = (m.sc * ppm, m.sc / m.aspect * ppm);
    let fits = zoom == 0 && tw <= bwd && th <= bhd;
    let k = m.sc * ppm;
    let (ox, oy) = if fits { (bx as f64 + (bwd - tw) / 2.0, by as f64 + (bhd - th) / 2.0) }
                   else { let q = m.pt(you.0, you.1); (bx as f64 + bwd / 2.0 - q.0 * k, by as f64 + bhd / 2.0 - q.1 * k) };
    let xs: Vec<f32> = m.ux.iter().map(|u| (ox + u * k) as f32).collect(); let ys: Vec<f32> = m.uy.iter().map(|u| (oy + u * k) as f32).collect();
    let old = c.clip; c.clip = [bx, by, bx + bw, by + bh];
    let rw = (bh / 16.0).clamp(3.0, 12.0);
    c.polyline(&xs, &ys, rw + 3.0, (0.92, 0.92, 0.92));
    c.polyline(&xs, &ys, rw, (0.05, 0.04, 0.04));
    let p = m.pt(m.start.0, m.start.1); let (px, py) = ((ox + p.0 * k) as f32, (oy + p.1 * k) as f32);
    c.cquad(px - 1.5, py - rw, 3.0, 2.0 * rw, (0.95, 0.95, 0.95));
    let r = (bh / 18.0).clamp(3.5, 11.0);
    for pass in 1..=2 {
        for &(id, x, z) in cars {
            if (pass == 2) != (id == 0) { continue; }
            let q = m.pt(x, z); let (qx, qy) = ((ox + q.0 * k) as f32, (oy + q.1 * k) as f32);
            if !(bx - r <= qx && qx <= bx + bw + r && by - r <= qy && qy <= by + bh + r) { continue; }
            let rr = if id == 0 { 1.35 * r } else { r };
            if id == 0 { c.disc(qx, qy, rr + 2.0, (0.98, 0.98, 0.98), 26); }
            c.disc(qx, qy, rr, (0.98, 0.78, 0.10), 26);
        }
    }
    c.clip = old;
}

pub fn height(h: usize) -> usize { (0.27 * h as f64).round().max(150.0).min(0.45 * h as f64) as usize }

pub fn mirror_on() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var("RACER_BAND_MIRROR").map_or(true, |v| v != "0")) }

pub fn draw(c: &mut Canvas, f: &Font, sf: &Font, h: &Hud, tm: Option<&TrackMap>) {
    c.clear();
    let (w, bh) = (c.w as f32, c.h as f32);
    c.clip = [0.0, 0.0, w, bh];
    let l = layout_k(w, bh, h.tk());
    let [mx, my, mw, mh] = l.mirror;
    if mirror_on() {
        c.quad(0.0, 0.0, w, my - 2.0, (0.0, 0.0, 0.0)); c.quad(0.0, my - 2.0, mx - 2.0, mh + 4.0, (0.0, 0.0, 0.0));
        c.quad(mx + mw + 2.0, my - 2.0, w - mx - mw - 2.0, mh + 4.0, (0.0, 0.0, 0.0)); c.quad(0.0, my + mh + 2.0, w, bh - my - mh - 2.0, (0.0, 0.0, 0.0));
        for (qx, qy, qw, qh) in [(mx - 2.0, my - 2.0, mw + 4.0, 2.0), (mx - 2.0, my + mh, mw + 4.0, 2.0), (mx - 2.0, my, 2.0, mh), (mx + mw, my, 2.0, mh)] { c.quad(qx, qy, qw, qh, (0.35, 0.35, 0.38)); }
    } else {
        c.quad(0.0, 0.0, w, bh, (0.0, 0.0, 0.0));
        c.cquad(mx - 2.0, my - 2.0, mw + 4.0, mh + 4.0, (0.35, 0.35, 0.38));
        c.cquad(mx, my, mw, mh, (0.03, 0.03, 0.04));
    }
    let [cx0, cy0, cw, _] = l.circ; let cell = cw / 2.0; let base_r = cell / (2.0 * 1.75);
    if !h.wrecked && !tyre_rings() { tyres(c, l.circ, h); }
    for (i, (ix, iy)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
        if h.wrecked || !tyre_rings() { break; }
        let rg = h.ring[i];
        traction(c, cx0 + (ix as f32 + 0.5) * cell, cy0 + (iy as f32 + 0.5) * cell, base_r, h.tc[i], (rg[0] as f32, rg[1] as f32, rg[2] as f32), 3.5);
    }
    tach(c, f, l.tach, h);
    let ts = text_scale(l.pos[3]);
    let prs = pos_rows(h);
    rows(c, f, l.pos, &prs, grow(if h.is_race { 0.8 * ts } else { ts }, h.tk(), rows_fit(f, l.pos, &prs)));
    let k = h.lastdone; let ns = h.sec_best.len(); let sk = k >= 1 && (k as usize) <= ns; let ki = (k - 1).max(0) as usize;
    let cur = if h.go && !h.done { h.t - h.lap_t0 } else { f64::NAN };
    let pick = |a: &[f64], b: &[f64]| if !sk { f64::NAN } else if a[ki].is_finite() { a[ki] } else { b[ki] };
    let (stime, sdel) = if sk && h.sec_now.len() == ns && h.sec_last.len() == ns && h.sec_dnow.len() == ns && h.sec_dlast.len() == ns { (pick(&h.sec_now, &h.sec_last), pick(&h.sec_dnow, &h.sec_dlast)) } else { (f64::NAN, f64::NAN) };
    let sec_lab = if sk { format!("SECTOR {k}:") } else { "SECTOR 1:".to_string() };
    let trs = [("CURRENT:", fmt_lapg(cur)), (&sec_lab[..], fmt_lapg(stime)), ("SELF SPLIT:", fmt_split(sdel)),
        ("BEST SPLIT:", if sk { fmt_lapg(h.sec_best[ki]) } else { "--:--.---".into() }), ("", if h.last.is_finite() && h.last > 0.0 { fmt_lapg(h.last) } else { "-------".into() })];
    timing(c, f, l.timing, h, &trs);
    if let Some(msg) = &h.seg_name {
        let [x0, y0, wm, hm] = l.mid; let dcx = x0 + wm / 2.0;
        let sw0 = sf.width(msg); let ssc = (((wm - 8.0) / sw0.max(1.0)) as f32).min(grow(1.0, h.tk(), hm / sf.lineh)); let sw = ssc * sw0;
        c.text(sf, (dcx - sw / 2.0).clamp(x0, (x0 + wm - sw).max(x0)), y0 + (hm - ssc * sf.lineh) / 2.0, msg, (0.95, 0.95, 0.95), ssc);
    } else if h.sec_delta.is_finite() && h.go && !h.done {
        let [x0, y0, wm, hm] = l.mid; let dcx = x0 + wm / 2.0;
        let numw = f.width("+00.00") * NUM_SC + 16.0; let dw = 120.0f32.max(wm - 2.0 * numw); let dh = (0.55 * hm).round(); let dy = y0 + (hm - dh) / 2.0;
        delta_bar(c, f, dcx, dy, dw, dh, h.sec_delta);
    }
    if let Some(m) = tm { map(c, m, l.map, &h.cars, h.you_xz, h.map_zoom); }
    let _ = lapfmt;
}

use bevy::asset::{Assets, RenderAssetUsages};
use bevy::image::{Image, ImageSampler};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub struct BandState { canvas: Canvas, image: Handle<Image>, map: Option<(racer_sim::world::MapLine, TrackMap)>, sd: SecDelta, last: Option<Hud>, banner: crate::sections::Banner, segfont: Font }

#[derive(Component)]
pub struct BandPart;

pub fn spawn(commands: &mut Commands, images: &mut Assets<Image>, w: u32, h: u32, track: &str) -> BandState {
    let bh = height(h as usize) as u32;
    let mut img = Image::new_fill(Extent3d { width: w, height: bh, depth_or_array_layers: 1 }, TextureDimension::D2, &[0, 0, 0, 255], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
    img.sampler = ImageSampler::nearest();
    let image = images.add(img);
    commands.spawn((Sprite { image: image.clone(), custom_size: Some(Vec2::new(w as f32, bh as f32)), ..default() }, Transform::from_xyz(0.0, (h - bh) as f32 / 2.0, 0.4), BandPart));
    BandState { canvas: Canvas::new(w as usize, bh as usize), image, map: None, sd: SecDelta::default(), last: None, banner: crate::sections::Banner::new(track), segfont: Font::load32() }
}

#[derive(Resource)]
pub struct BandMirror { pub cam: Entity }
const MIRROR_FOVX_DEG: f32 = 62.0;

pub fn spawn_mirror(commands: &mut Commands, images: &mut Assets<Image>, w: u32, h: u32, fog: bevy::pbr::DistanceFog) -> Option<BandMirror> {
    use bevy::camera::{visibility::RenderLayers, RenderTarget};
    if !mirror_on() { return None; }
    let l = layout_k(w as f32, height(h as usize) as f32, crate::hud::text_size()); let [mx, my, mw, mh] = l.mirror;
    let (pw, ph) = (mw.round() as u32, mh.round() as u32);
    let img = images.add(Image::new_target_texture(pw, ph, TextureFormat::Rgba8Unorm, Some(TextureFormat::Rgba8UnormSrgb)));
    let aspect = mw / mh; let fov = 2.0 * ((MIRROR_FOVX_DEG.to_radians() / 2.0).tan() / aspect).atan();
    let cam = commands.spawn((
        Camera3d::default(), Camera { order: -1, ..default() }, bevy::camera::Hdr, bevy::core_pipeline::tonemapping::Tonemapping::None, bevy::core_pipeline::tonemapping::DebandDither::Disabled,
        Projection::Perspective(PerspectiveProjection { fov, near: 0.35, far: crate::camera::FAR, ..default() }), Msaa::Off,
        RenderTarget::Image(img.clone().into()), fog, Transform::default(),
        RenderLayers::from_layers(&[0, crate::view::LAYER_OBJ_MIRROR, crate::view::LAYER_TRACK_MIRROR, crate::view::LAYER_CAR_MIRROR]), crate::view::MirrorCam,
    )).id();
    commands.spawn((Sprite { image: img, custom_size: Some(Vec2::new(mw.round(), mh.round())), flip_x: true, ..default() },
                    Transform::from_xyz(mx + mw / 2.0 - w as f32 / 2.0, h as f32 / 2.0 - (my + mh / 2.0), 0.3), BandPart));
    Some(BandMirror { cam })
}

pub fn mirror_pose(p: &crate::camera::CarPose) -> Transform {
    let (fx, fz) = ((p.theta as f32).cos(), -(p.theta as f32).sin());
    let (ex, ey) = (-0.55 + 0.095, 0.30 + 0.40 + 0.25);
    let eye = Vec3::new(p.x as f32 + ex * fx, p.y as f32 + ey, -(p.z as f32) + ex * fz);
    Transform::from_translation(eye).looking_at(eye + Vec3::new(-10.0 * fx, -0.25, -10.0 * fz), Vec3::Y)
}

pub fn pos_of(h: &Hud) -> (usize, usize) {
    let pk = h.stand.iter().position(|e| e.0 == 0).map_or(1, |p| p + 1);
    (pk, h.stand.len().max(pk))
}

pub fn pos_rows(h: &Hud) -> Vec<(&'static str, String)> {
    let (pos, lapn) = match h.rank {
        racer_sim::world::Rank::Own => (Some(pos_of(h)), h.laps),
        racer_sim::world::Rank::Hidden => (None, h.laps),
        racer_sim::world::Rank::Of { pos, field, laps } => (Some((pos, field)), laps),
    };
    let mut rs: Vec<(&'static str, String)> = Vec::new();
    if let Some((pk, nf)) = pos { rs.push(("POS:", format!("{pk}/{nf}"))); }
    rs.push(("LAPS:", format!("{}/{}", lapn, if h.is_race { h.laps_r.to_string() } else { "--".into() })));
    if h.is_race && h.rank == racer_sim::world::Rank::Own { rs.push(("INC:", format!("{}x", h.inc))); }
    rs
}

fn overlay_key(h: &Hud) -> Hud {
    let up = h.flag != 0 || h.meatball;
    Hud { flag: h.flag, meatball: h.meatball, board: h.board, band: true, countdown: h.countdown.map(f64::ceil), start_prompt: h.start_prompt.map(|t| (t * 12.0).floor() / 12.0), t: if up { h.t } else { 0.0 },
          stand: if h.board { h.stand.clone() } else { Vec::new() }, laps: h.laps, laps_r: h.laps_r, drivers: h.drivers.clone(), fps: h.fps.clone(), steady: h.steady.clone(), notice: h.notice.clone(),
          pad: h.pad, wrecked: h.wrecked, pit_stop: h.pit_stop, pit_left: if h.pit_stop { h.pit_left } else { 0 }, restored: h.restored, pit_own: h.pit_own, pit_hint: h.pit_hint, pit_aborted: h.pit_aborted, wheel_off: h.wheel_off, instant: h.instant, replay: h.replay, band_hidden: h.band_hidden, pitin: h.pitin, gpu_warn: h.gpu_warn.clone(), label: h.label.clone(), label_rgb: h.label_rgb, you: h.you.clone(), driver_rgb: h.driver_rgb.clone(), text_k: h.text_k, ..Default::default() }
}

#[allow(clippy::too_many_arguments)]
pub fn tick(b: &mut BandState, hud: &mut Hud, font: &Font, overlay: &mut Canvas, overlay_img: &Handle<Image>, overlay_last: &mut Option<Hud>, images: &mut Assets<Image>) {
    b.banner.step(hud.lapdist, hud.lap_len, hud.t);
    hud.seg_name = hud.seg_name.take().or_else(|| crate::sections::forced()).or_else(|| b.banner.showing(hud.t).map(str::to_string));
    hud.sec_delta = if hud.seg_name.is_some() { b.sd.reset() } else { b.sd.step(hud.delta, hud.dvalid, hud.laps) };
    if b.last.as_ref() != Some(&*hud) {
        if let Some(l) = &hud.line { if b.map.as_ref().map_or(true, |m| m.0 != *l) { b.map = TrackMap::build(&l.0 .0, &l.0 .1).map(|t| (l.clone(), t)); } }
        draw(&mut b.canvas, font, &b.segfont, hud, b.map.as_ref().map(|m| &m.1));
        if let Some(mut img) = images.get_mut(&b.image) { img.data = Some(b.canvas.rgba8()); }
        b.last = Some(hud.clone());
    }
    let key = overlay_key(hud);
    if overlay_last.as_ref() != Some(&key) {
        crate::hud::draw_overlay(overlay, font, hud);
        if let Some(mut img) = images.get_mut(overlay_img) { img.data = Some(overlay.rgba8()); }
        *overlay_last = Some(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rev_counter_reads_the_engine_temperatures_in_c() {
        let f = Font::load();
        let t = |e: Option<(f64, f64)>| tach_texts(&f, [0.0, 0.0, 200.0, 200.0], &Hud { engine_c: e, ..Default::default() }).temp.3;
        assert_eq!(t(Some((87.6, 104.2))), "88/104C");
        assert_eq!(t(Some((25.6, 25.6))), "26/26C");
        assert_eq!(t(None), "75/70C", "without the model: the warm figures");
    }

    #[test]
    fn pos_counts_every_car_of_the_standings() {
        let stand: Vec<(i64, f64)> = [3, 1, 4, 5, 6, 2, 0, 7].iter().map(|&i| (i, 1.0)).collect();
        for (is_race, nai) in [(true, 0), (false, 6), (true, 6)] { assert_eq!(pos_of(&Hud { stand: stand.clone(), is_race, nai, ..Default::default() }), (7, 8)); }
        assert_eq!(pos_of(&Hud::default()), (1, 1), "alone, no standings");
    }

    #[test]
    fn the_gpu_warning_is_drawn() {
        let f = Font::load();
        let lines = crate::gpuwarn::lines(crate::gpuwarn::Cause::Software, true);
        for draw in [crate::hud::draw as fn(&mut Canvas, &Font, &Hud), crate::hud::draw_overlay] {
            let (mut a, mut b) = (Canvas::new(1024, 768), Canvas::new(1024, 768));
            draw(&mut a, &f, &Hud::default());
            draw(&mut b, &f, &Hud { gpu_warn: lines.clone(), ..Default::default() });
            assert!(a.px != b.px);
        }
        assert!(overlay_key(&Hud { gpu_warn: lines.clone(), ..Default::default() }) != overlay_key(&Hud::default()), "the overlay redraws for it");
    }

    #[test]
    fn the_band_at_each_text_size() {
        let f = Font::load(); let sf = Font::load32();
        let (w, hh) = (1280usize, 720usize); let bh = height(hh);
        let (mut rpm_sc, mut pics) = (Vec::new(), Vec::new());
        for k in [0.8f32, 1.0, 1.25, 2.0] {
            let mut h = sample();
            h.text_k = crate::hud::TextK(k); h.label = "Ann: Vanwall".into(); h.pit_stop = true; h.pit_left = 7;
            h.steady = Some("Auto shift: press Y on the game pad to shift yourself".into()); h.notice = Some("Automatic shifting on".into());
            let mut band = Canvas::new(w, bh);
            let tm = TrackMap::build(&h.line.as_ref().unwrap().0 .0, &h.line.as_ref().unwrap().0 .1);
            draw(&mut band, &f, &sf, &h, tm.as_ref());
            let mut ov = Canvas::new(w, hh);
            crate::hud::draw_overlay(&mut ov, &f, &h);
            let t = tach_texts(&f, layout_k(w as f32, bh as f32, k).tach, &h);
            rpm_sc.push(t.rpm.2);
            pics.push((band.rgba8(), ov.rgba8()));
            if let Ok(dir) = std::env::var("TEXTSIZE_SHOT_DIR") {
                let mut out = vec![0u8; w * hh * 3];
                for y in 0..hh { for x in 0..w {
                    let bg = if y < bh { let p = band.at(x, y); [p[0], p[1], p[2]] } else if y < hh / 2 { [0.55, 0.68, 0.82] } else { [0.32, 0.34, 0.33] };
                    let o = ov.at(x, y);
                    for c in 0..3 { out[(y * w + x) * 3 + c] = ((o[c] + bg[c] * (1.0 - o[3])).clamp(0.0, 1.0) * 255.0 + 0.5) as u8; }
                } }
                let file = std::fs::File::create(format!("{dir}/racing_hud_text_{:03}.png", (k * 100.0).round() as i32)).unwrap();
                let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, hh as u32);
                enc.set_color(png::ColorType::Rgb); enc.set_depth(png::BitDepth::Eight);
                enc.write_header().unwrap().write_image_data(&out).unwrap();
            }
        }
        assert!(rpm_sc.windows(2).all(|p| p[1] > p[0]), "the RPM word's scale {rpm_sc:?}");
        for i in 1..pics.len() { assert!(pics[i].0 != pics[i - 1].0 && pics[i].1 != pics[i - 1].1, "picture {i} is drawn at its size"); }
    }

    #[test]
    fn a_network_race_shows_no_live_aids() {
        let f = Font::load(); let sf = Font::load32();
        let (w, hh) = (1280usize, 720usize);
        let rgb = |k: &str| { let c = iq_sgwplay::seats::colour_rgb(k).unwrap(); (c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0) };
        let mut h = sample();
        h.nai = 2; h.board = true; h.laps = 1; h.laps_r = 3;
        h.drivers = vec!["Driver 1 (Eagle)".into(), "Driver 2 (Ferrari)".into(), "Bob".into(), "Cy".into()];
        h.driver_rgb = vec![None, None, Some(rgb("orange")), Some(rgb("green"))];
        h.stand = vec![(3, 1.0), (0, 0.99), (1, 0.98), (4, 0.97), (2, 0.96)];
        h.label = "Ann: Vanwall".into(); h.label_rgb = Some(rgb("sky")); h.you = "Ann".into();
        let bh = height(hh);
        let mut band = Canvas::new(w, bh);
        let tm = TrackMap::build(&h.line.as_ref().unwrap().0 .0, &h.line.as_ref().unwrap().0 .1);
        draw(&mut band, &f, &sf, &h, tm.as_ref());
        let mut ov = Canvas::new(w, hh);
        crate::hud::draw_overlay(&mut ov, &f, &h);
        if let Ok(dir) = std::env::var("AIDS_SHOT_DIR") {
            let mut out = vec![0u8; w * hh * 3];
            for y in 0..hh { for x in 0..w {
                let bg = if y < bh { let p = band.at(x, y); [p[0], p[1], p[2]] } else if y < hh / 2 { [0.55, 0.68, 0.82] } else { [0.32, 0.34, 0.33] };
                let o = ov.at(x, y);
                for k in 0..3 { out[(y * w + x) * 3 + k] = ((o[k] + bg[k] * (1.0 - o[3])).clamp(0.0, 1.0) * 255.0 + 0.5) as u8; }
            } }
            let file = std::fs::File::create(format!("{dir}/racing_hud_no_live_aids.png")).unwrap();
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, hh as u32);
            enc.set_color(png::ColorType::Rgb); enc.set_depth(png::BitDepth::Eight);
            enc.write_header().unwrap().write_image_data(&out).unwrap();
        }
        let top = bh;
        let near = |p: [f32; 4], c: Rgb| p[3] > 0.9 && (p[0] - c.0).abs() < 0.08 && (p[1] - c.1).abs() < 0.08 && (p[2] - c.2).abs() < 0.08;
        let found = |x0: usize, x1: usize, y0: usize, y1: usize, c: Rgb| (y0..y1).any(|y| (x0..x1).any(|x| near(ov.at(x, y), c)));
        let lit = |x0: usize, x1: usize, y0: usize, y1: usize| (y0..y1).any(|y| (x0..x1).any(|x| ov.at(x, y)[3] > 0.5));
        assert!(!lit(w / 2, w, top, top + 140), "nothing at the top right of the 3D view (no label, no 'Aids in use' list)");
        let board_y = height(hh) + 24;
        assert!(found(24, 700, board_y, board_y + 120, rgb("orange")), "Bob's row on the board, in his colour");
        let (r, sc, rows, _, _) = crate::hud::board_place(w as f32, hh as f32, &f, &h);
        assert!((r[2] - (rows.iter().map(|t| f.width(t) * sc).fold(0.0, f32::max) + 32.0)).abs() < 0.01);
    }

    #[test]
    fn pos_shows_the_followed_car_or_nothing() {
        use racer_sim::world::Rank;
        let mut h = sample(); h.laps = 1; h.inc = 4;
        assert_eq!(pos_rows(&h), vec![("POS:", "1/3".to_string()), ("LAPS:", "1/3".into()), ("INC:", "4x".into())]);
        h.rank = Rank::Of { pos: 2, field: 5, laps: 2 };
        assert_eq!(pos_rows(&h), vec![("POS:", "2/5".to_string()), ("LAPS:", "2/3".into())], "the followed car's; no incidents of yours");
        h.rank = Rank::Hidden; h.is_race = false; h.replay = true;
        assert_eq!(pos_rows(&h), vec![("LAPS:", "1/--".to_string())], "a replay without standings: no POS");
    }

    fn sample() -> Hud {
        let line: Vec<(f64, f64)> = (0..400).map(|i| { let a = std::f64::consts::TAU * i as f64 / 400.0; (1200.0 * a.cos(), 500.0 * a.sin()) }).collect();
        let mut h = Hud { kmh: 137.6, rpm: 8000.0, revlim: crate::hud::REV_LIMIT, gear: 2, is_race: true, go: true, t: 40.0, lap_t0: 14.47, laps: 0, laps_r: 3, nai: 2, lap_len: 5757.0,
            secs: vec![0.0, 2000.0], sec_now: vec![62.5, f64::NAN], sec_last: vec![f64::NAN; 2], sec_dnow: vec![-0.25, f64::NAN], sec_dlast: vec![f64::NAN; 2], sec_best: vec![62.5, f64::NAN], lastdone: 1,
            stand: vec![(0, 1.0), (1, 0.99), (2, 0.98)], band: true, sec_delta: -0.31, you_xz: (1200.0, 0.0), ..Default::default() };
        h.tc = [[0.3, 0.9, 1.24], [-0.2, -0.6, 1.24], [0.8, 0.1, 1.53], [0.9, 0.0, 1.53]]; h.ring = [[0.2, 0.45, 1.0]; 4];
        h.cars = vec![(0, 1200.0, 0.0), (1, 0.0, 500.0), (2, -1200.0, 0.0)];
        h.line = Some(racer_sim::world::MapLine(std::sync::Arc::new((line.iter().map(|p| p.0).collect(), line.iter().map(|p| p.1).collect(), (0..400).map(|i| i as f64 * 15.0).collect(), 6000.0))));
        h
    }

    #[test]
    fn layout_is_julias_at_1080p() {
        assert_eq!(height(1080), 292); assert_eq!(height(720), 194); assert_eq!(height(400), 150);
        let l = layout(1920.0, 292.0);
        assert_eq!(l.circ, [8.0, 8.0, 276.0, 276.0]);
        assert_eq!(l.pos, [292.0, 8.0, 152.0, 276.0]);
        assert_eq!(l.tach, [452.0, 8.0, 221.0, 276.0]);
        assert_eq!(l.map[2], 372.6f32.min(499.2));
        assert_eq!(l.timing[2], 290.0);
        assert_eq!(l.mid[3], 58.0);
        assert!((l.mirror[3] - (292.0 - 24.0 - 58.0)).abs() < 1e-3);
    }

    #[test]
    fn formats_match_julia() {
        assert_eq!(fmt_lapg(92.1), "1:32.100"); assert_eq!(fmt_lapg(f64::NAN), "--:--.---"); assert_eq!(fmt_lapg(59.9996), "1:00.000");
        assert_eq!(fmt_split(-0.2504), "-0.250"); assert_eq!(fmt_split(1.5), "+1.500"); assert_eq!(fmt_split(f64::NAN), "--.---");
    }

    #[test]
    fn the_delta_since_the_bar_came_back_runs_across_the_line() {
        let mut s = SecDelta::default();
        assert!(s.step(0.4, false, 0).is_nan());
        assert_eq!(s.step(0.4, true, 0), 0.0);
        assert!((s.step(0.9, true, 0) - 0.5).abs() < 1e-12);
        assert!((s.step(0.0, true, 1) - 0.5).abs() < 1e-12);
        assert!((s.step(0.2, true, 1) - 0.7).abs() < 1e-12);
    }

    #[test]
    fn a_narrow_band_keeps_its_rear_view_and_a_16_9_band_is_unchanged() {
        let l = layout(1024.0, 207.0);
        assert!(l.mirror[2] >= 2.0 * l.mirror[3] && l.mirror[3] > 60.0, "{:?}", l.mirror);
        assert!(l.circ[1] > 8.0 && l.circ[1] + l.circ[3] < 207.0 - 8.0, "centred: {:?}", l.circ);
        assert!(l.map[0] + l.map[2] <= 1024.0 - 8.0 + 1e-3);
        for (w, bh) in [(1280.0f32, 194.0f32), (1366.0, 207.0), (1440.0, 219.0), (1920.0, 292.0)] {
            let (a, b) = (layout(w, bh), layout_raw(w, bh, 1.0));
            assert_eq!((a.circ, a.pos, a.tach, a.mirror, a.mid, a.timing, a.map), (b.circ, b.pos, b.tach, b.mirror, b.mid, b.timing, b.map), "{w}");
        }
    }
    #[test]
    fn the_band_draws_every_element() {
        let f = Font::load(); let h = sample(); let mut c = Canvas::new(1280, 194);
        let tm = TrackMap::build(&h.line.as_ref().unwrap().0 .0, &h.line.as_ref().unwrap().0 .1);
        let sf = Font::load32();
        draw(&mut c, &f, &sf, &h, tm.as_ref());
        let l = layout(1280.0, 194.0);
        let lit = |b: [f32; 4], min: f32| (b[1] as usize..(b[1] + b[3]) as usize).any(|y| (b[0] as usize..(b[0] + b[2]) as usize).any(|x| { let p = c.at(x, y); p[0].max(p[1]).max(p[2]) > min }));
        assert_eq!(c.at(5, 5), [0.0, 0.0, 0.0, 1.0], "the band is opaque black");
        assert!(lit(l.circ, 0.3), "traction circles"); assert!(lit(l.tach, 0.5), "rev counter"); assert!(lit(l.pos, 0.5), "POS box text");
        assert!(lit(l.timing, 0.5), "timing text"); assert!(lit(l.map, 0.5), "map"); assert!(lit(l.mid, 0.5), "delta bar");
        assert!(c.at(l.mirror[0] as usize - 2, 20)[0] > 0.3, "mirror frame");
        let (b, lw) = tyre_boxes(l.circ, None, None); let fl = b[0];
        assert!((fl[1] as usize..(fl[1] + fl[3]) as usize).any(|y| { let p = c.at(fl[0] as usize + 1, y); (p[0] - TYRE_UNKNOWN.0).abs() < 0.05 && (p[2] - TYRE_UNKNOWN.2).abs() < 0.05 }), "FL outline grey");
        let w = (0.6 * lw).max(1.5); let (dx, dy) = (-0.9 / 1.24 * (fl[2] / 2.0 - w), -0.3 / 1.24 * (fl[3] / 2.0 - w));
        let dot = c.at((fl[0] + fl[2] / 2.0 + dx) as usize, (fl[1] + fl[3] / 2.0 + dy) as usize); assert!(dot[0] > 0.85 && dot[1] > 0.85 && dot[2] > 0.85, "dot {dot:?}");
    }

    #[test]
    fn tyre_ellipses_show_the_state_in_colour() {
        let f = Font::load(); let sf = Font::load32();
        let near = |p: [f32; 4], c: Rgb| (p[0] - c.0).abs() < 0.06 && (p[1] - c.1).abs() < 0.06 && (p[2] - c.2).abs() < 0.06;
        let p55 = [[0.2032, 0.1798], [0.254, 0.1897]];
        for (w, hh) in [(1280usize, 720usize), (1600, 900), (1920, 1080), (1024, 768)] {
            let bh = height(hh);
            for patch in [None, Some(p55)] {
            let pp = patch.unwrap_or(PATCH_DEFAULT);
            for states in [[-1i8, 0, 1, 0], [1, -1, 0, 1], [0, 1, -1, -1]] {
                let mut h = sample(); h.tc = [[0.0; 3]; 4]; h.tyre = Some(states); h.patch = patch;
                let mut c = Canvas::new(w, bh); draw(&mut c, &f, &sf, &h, None);
                let l = layout_k(w as f32, bh as f32, h.tk()); let (b, lw) = tyre_boxes(l.circ, patch, None);
                assert!(b[0][0] + b[0][2] < b[1][0] && b[2][0] + b[2][2] < b[3][0] && b[0][1] + b[0][3] < b[2][1] && b[1][1] + b[1][3] < b[3][1], "{w}x{hh} {b:?}");
                for k in 0..4 { assert!(b[k][0] >= l.circ[0] && b[k][1] >= l.circ[1] && b[k][0] + b[k][2] <= l.circ[0] + l.circ[2] && b[k][1] + b[k][3] <= l.circ[1] + l.circ[3]); }
                assert!(b[0][2] >= 24.0 && b[0][3] >= 20.0 && lw >= 2.0, "readable at {w}x{hh}: {b:?} {lw}");
                for k in 0..4 {
                    let [pw, pl] = pp[k / 2];
                    assert!(((b[k][2] / b[k][3]) as f64 - pw / pl).abs() < 0.08, "{w}x{hh} tyre {k}: {:?} not the patch {pw} x {pl}", b[k]);
                    assert!(b[k][2] > b[k][3], "{w}x{hh} tyre {k}: wider than long {:?}", b[k]);
                    assert_eq!(b[k][2..], b[k ^ 1][2..], "{w}x{hh}: an axle's two patches");
                }
                assert!(((b[2][2] / b[0][2]) as f64 - pp[1][0] / pp[0][0]).abs() < 0.06 && b[2][2] > b[0][2], "{w}x{hh}: rear / front width {b:?}");
                for (k, st) in states.iter().enumerate() {
                    let [x, y, bw, bhh] = b[k]; let lt = tyre_line(Some(*st), lw);
                    let col = match st { -1 => TYRE_COLD, 0 => TYRE_OK, _ => TYRE_HOT };
                    let others: Vec<Rgb> = [TYRE_COLD, TYRE_OK, TYRE_HOT].into_iter().filter(|o| *o != col).collect();
                    for yy in (y as usize)..((y + bhh) as usize) { for xx in (x as usize)..((x + bw) as usize) { assert!(!others.iter().any(|o| near(c.at(xx, yy), *o)), "{w}x{hh} tyre {k}: another state's colour"); } }
                    let (cx, cy, rx, ry) = (x + bw / 2.0, y + bhh / 2.0, bw / 2.0 - lt / 2.0, bhh / 2.0 - lt / 2.0);
                    let px = |fx: f32, fy: f32| c.at((fx - 0.5).round() as usize, (fy - 0.5).round() as usize);
                    for d in (0..360).step_by(3) { let a = (d as f32).to_radians(); assert!(near(px(cx + rx * a.cos(), cy + ry * a.sin()), col), "{w}x{hh} tyre {k} state {st}: a gap at {d} deg"); }
                    for (fx, fy) in [(x + 0.5 * lt, y + 0.5 * lt), (x + bw - 0.5 * lt, y + 0.5 * lt), (x + 0.5 * lt, y + bhh - 0.5 * lt), (x + bw - 0.5 * lt, y + bhh - 0.5 * lt),
                                     (x + 0.5 * lt, cy - 0.35 * bhh), (x + bw - 0.5 * lt, cy + 0.35 * bhh), (cx - 0.35 * bw, y + 0.5 * lt), (cx + 0.35 * bw, y + bhh - 0.5 * lt)] {
                        assert!(!near(px(fx, fy), col), "{w}x{hh} tyre {k}: square at ({fx}, {fy}) of {:?}", b[k]);
                    }
                    let m = c.at(cx as usize, cy as usize); assert!(m[0] + m[1] + m[2] < 0.05, "{w}x{hh} tyre {k} filled: {m:?}");
                    let width = ((x as usize)..(cx as usize)).filter(|&xx| near(c.at(xx, cy as usize), col)).count() as f32;
                    assert!((width - lt).abs() <= 1.5, "{w}x{hh} tyre {k} state {st}: line {width} vs {lt}");
                }
                assert!(tyre_line(Some(-1), lw) < tyre_line(Some(0), lw) && tyre_line(Some(0), lw) + 1.0 < tyre_line(Some(1), lw), "{w}x{hh} weights at {lw}");
            }
            }
        }
        let mut h = sample(); h.tc = [[0.0; 3]; 4]; h.tyre = None;
        let mut c = Canvas::new(1280, height(720)); draw(&mut c, &f, &sf, &h, None);
        let (b, _) = tyre_boxes(layout(1280.0, height(720) as f32).circ, None, None);
        for k in 0..4 { let [x, y, bw, bhh] = b[k]; for yy in (y as usize)..((y + bhh) as usize) { for xx in (x as usize)..((x + bw) as usize) { let p = c.at(xx, yy); assert!(!(near(p, TYRE_COLD) || near(p, TYRE_OK) || near(p, TYRE_HOT)), "unknown shows no state colour"); } } }
    }

    fn moments() -> [(&'static str, [f64; 4]); 3] {
        let (f0, r0) = (1300.0, 1730.0); let k = |z: [f64; 4]| [z[0] / f0, z[1] / f0, z[2] / r0, z[3] / r0];
        [("static", [1.0; 4]), ("braking", k([f0 + 900.0, f0 + 900.0, r0 - 900.0, r0 - 900.0])), ("left", k([f0 - 900.0, f0 + 900.0, r0 - 1100.0, r0 + 1100.0]))]
    }

    #[test]
    fn tyre_ellipses_follow_the_load() {
        let f = Font::load(); let sf = Font::load32();
        let near = |p: [f32; 4], c: Rgb| (p[0] - c.0).abs() < 0.06 && (p[1] - c.1).abs() < 0.06 && (p[2] - c.2).abs() < 0.06;
        for (w, hh) in [(1280usize, 720usize), (1600, 900), (1920, 1080), (1024, 768)] {
            let bh = height(hh);
            let l = layout_k(w as f32, bh as f32, sample().tk()); let cell = l.circ[2] / 2.0;
            let pic = |k: Option<[f64; 4]>| { let mut h = sample(); h.tc = [[0.0; 3]; 4]; h.tyre = Some([0, -1, 1, 0]); h.patch_k = k; let mut c = Canvas::new(w, bh); draw(&mut c, &f, &sf, &h, None); c };
            let cols = [TYRE_OK, TYRE_COLD, TYRE_HOT, TYRE_OK];
            let ext = |c: &Canvas, i: usize| {
                let (cx, cy) = (l.circ[0] + ((i % 2) as f32 + 0.5) * cell, l.circ[1] + ((i / 2) as f32 + 0.5) * cell);
                let xs: Vec<usize> = ((cx - cell / 2.0) as usize..(cx + cell / 2.0) as usize).filter(|&x| near(c.at(x, cy as usize), cols[i])).collect();
                let ys: Vec<usize> = ((cy - cell / 2.0) as usize..(cy + cell / 2.0) as usize).filter(|&y| near(c.at(cx as usize, y), cols[i])).collect();
                if xs.is_empty() || ys.is_empty() { return (0.0, 0.0); }
                ((xs[xs.len() - 1] - xs[0] + 1) as f32, (ys[ys.len() - 1] - ys[0] + 1) as f32)
            };
            let base = pic(None); let e0: Vec<(f32, f32)> = (0..4).map(|i| ext(&base, i)).collect();
            let area = |c: &Canvas, i: usize| { let (a, b) = ext(c, i); a * b / (e0[i].0 * e0[i].1) };
            let [_, (_, kb), (_, kl)] = moments();
            let br = pic(Some(kb)); let ab: Vec<f32> = (0..4).map(|i| area(&br, i)).collect();
            assert!(ab[0] > 1.4 && ab[1] > 1.4 && ab[2] < 0.65 && ab[3] < 0.65, "{w}x{hh} braking: {ab:?}");
            for i in 0..4 { assert!((ab[i] as f64 / kb[i] - 1.0).abs() < 0.25, "{w}x{hh} braking tyre {i}: area {} for {}", ab[i], kb[i]); }
            let (fw, fl) = (ext(&br, 0).0 / e0[0].0, ext(&br, 0).1 / e0[0].1); assert!(fl > fw + 0.15 && fw >= 1.0, "{w}x{hh}: width {fw} length {fl}");
            let lf = pic(Some(kl)); let al: Vec<f32> = (0..4).map(|i| area(&lf, i)).collect();
            assert!(al[1] > 1.4 && al[3] > 1.4 && al[0] < 0.6 && al[2] < 0.6, "{w}x{hh} left corner: {al:?}");
            let up = pic(Some([1.6, 1.0, 1.0, 0.0])); let a3 = area(&up, 3);
            assert!(a3 > 0.0 && a3 < 0.3, "{w}x{hh} lifted RR: {a3}");
            let (b, lw) = tyre_boxes(l.circ, None, Some([9.0; 4]));
            for i in 0..4 { let (x0, y0) = (l.circ[0] + (i % 2) as f32 * cell, l.circ[1] + (i / 2) as f32 * cell); assert!(b[i][0] >= x0 && b[i][1] >= y0 && b[i][0] + b[i][2] <= x0 + cell && b[i][1] + b[i][3] <= y0 + cell, "{w}x{hh} {i}: {:?}", b[i]); }
            for (c, k, i) in [(&br, kb, 0usize), (&br, kb, 2), (&lf, kl, 1), (&up, [1.6, 1.0, 1.0, 0.0], 3)] {
                let (bb, _) = tyre_boxes(l.circ, None, Some(k));
                let [x, _, _, bhh] = bb[i]; let cy = (bb[i][1] + bhh / 2.0) as usize; let st = [Some(0i8), Some(-1), Some(1), Some(0)][i];
                let width = ((x as usize)..((x + bb[i][2] / 2.0) as usize)).filter(|&xx| near(c.at(xx, cy), cols[i])).count() as f32;
                assert!((width - tyre_line(st, lw)).abs() <= 1.5, "{w}x{hh} tyre {i}: line {width}");
            }
            for k in [None, Some([f64::NAN; 4]), Some([1.0; 4])] { assert_eq!(tyre_boxes(l.circ, None, k).0, tyre_boxes(l.circ, None, None).0); }
            assert!(pic(Some([f64::NAN; 4])).px == base.px && pic(Some([1.0; 4])).px == base.px, "{w}x{hh}: not known is the base");
        }
        assert_eq!(patch_scale(None), (1.0, 1.0)); assert_eq!(patch_scale(Some(f64::INFINITY)), (1.0, 1.0));
        let (sw, sl) = patch_scale(Some(2.0)); assert!(((sw * sl) as f64 - 2.0).abs() < 1e-5 && sl > sw);
    }

    #[test]
    fn tyre_colours_are_muted_and_apart() {
        let luma = |c: Rgb| 0.2126 * c.0 + 0.7152 * c.1 + 0.0722 * c.2;
        let sat = |c: Rgb| { let (mx, mn) = (c.0.max(c.1).max(c.2), c.0.min(c.1).min(c.2)); let l = (mx + mn) / 2.0; (mx - mn) / (1.0 - (2.0 * l - 1.0).abs()) };
        let old = [(0.42, 0.54, 0.70), (0.55, 0.68, 0.46), (0.66, 0.31, 0.26)];
        for (c, o) in [TYRE_COLD, TYRE_OK, TYRE_HOT].into_iter().zip(old) {
            assert!(sat(c) <= 0.30 && sat(c) < sat(o) && c.0.max(c.1).max(c.2) <= 0.45, "{c:?} loud");
            assert!((0.22..0.45).contains(&luma(c)) && luma(c) <= 0.71 * luma(o), "{c:?}: brighter than the HUD's dim elements");
        }
        assert!(sat(TYRE_UNKNOWN) < 0.1 && luma(TYRE_UNKNOWN) < luma(TYRE_HOT));
        assert!(luma(TYRE_OK) > luma(TYRE_COLD) + 0.05 && luma(TYRE_COLD) > luma(TYRE_HOT) + 0.05, "lightness order");
        let d = |a: Rgb, b: Rgb| (a.0 - b.0).abs().max((a.1 - b.1).abs()).max((a.2 - b.2).abs());
        let all = [TYRE_COLD, TYRE_OK, TYRE_HOT, TYRE_UNKNOWN];
        for i in 0..4 { for j in i + 1..4 { assert!(d(all[i], all[j]) > 0.13, "{:?} {:?}", all[i], all[j]); } }
    }

    #[test]
    fn tyre_band_pictures() {
        let Ok(dir) = std::env::var("TYRE_SHOT_DIR") else { return };
        let f = Font::load(); let sf = Font::load32();
        let (w, hh) = (1600usize, 900usize); let bh = height(hh);
        let p55 = Some([[0.2032, 0.1798], [0.254, 0.1897]]);
        let mut runs: Vec<(Option<[i8; 4]>, Option<[f64; 4]>)> = moments().iter().map(|(_, k)| (Some([0i8, 0, -1, -1]), Some(*k))).collect();
        runs.extend([(Some([-1i8, 0, 1, 0]), None), (None, None)]);
        let n = runs.len();
        let bands: Vec<Canvas> = runs.into_iter().map(|(st, k)| {
            let mut h = sample(); h.tyre = st; h.patch = p55; h.patch_k = k; h.tc = [[0.0; 3]; 4];
            let tm = TrackMap::build(&h.line.as_ref().unwrap().0 .0, &h.line.as_ref().unwrap().0 .1);
            let mut c = Canvas::new(w, bh); draw(&mut c, &f, &sf, &h, tm.as_ref()); c
        }).collect();
        let png = |name: &str, pw: usize, ph: usize, px: &dyn Fn(usize, usize) -> [f32; 3]| {
            let mut out = vec![0u8; pw * ph * 3];
            for y in 0..ph { for x in 0..pw { let p = px(x, y); for k in 0..3 { out[(y * pw + x) * 3 + k] = (p[k].clamp(0.0, 1.0) * 255.0 + 0.5) as u8; } } }
            let file = std::fs::File::create(format!("{dir}/{name}")).unwrap();
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), pw as u32, ph as u32);
            enc.set_color(png::ColorType::Rgb); enc.set_depth(png::BitDepth::Eight);
            enc.write_header().unwrap().write_image_data(&out).unwrap();
        };
        let gap = 6;
        png("tyre_band_states.png", w, n * bh + (n - 1) * gap, &|x, y| { let (i, yy) = (y / (bh + gap), y % (bh + gap)); if yy >= bh { [0.5; 3] } else { let p = bands[i].at(x, yy); [p[0], p[1], p[2]] } });
        let circ = layout_k(w as f32, bh as f32, sample().tk()).circ; let (cx0, cy0, cs) = (circ[0] as usize, circ[1] as usize, circ[2] as usize); let z = 4;
        png("tyre_band_zoom.png", n * cs * z + (n - 1) * gap, cs * z, &|x, y| { let (i, xx) = (x / (cs * z + gap), x % (cs * z + gap)); if xx >= cs * z { [0.5; 3] } else { let p = bands[i].at(cx0 + xx / z, (cy0 + y / z).min(bh - 1)); [p[0], p[1], p[2]] } });
    }

    #[test]
    fn traction_circle_is_round() {
        let mut c = Canvas::new(200, 200);
        traction(&mut c, 100.0, 100.0, 40.0, [0.0, 0.0, 1.38], (0.9, 0.9, 0.9), 3.0);
        let on = |x: usize, y: usize| c.at(x, y)[0] > 0.8;
        let xs: Vec<usize> = (0..200).filter(|&x| on(x, 100)).collect(); let ys: Vec<usize> = (0..200).filter(|&y| on(100, y)).collect();
        let (wx, wy) = (xs.last().unwrap() - xs[0], ys.last().unwrap() - ys[0]);
        assert!(wx.abs_diff(wy) <= 1 && wx > 70, "ring {wx} x {wy}");
    }

    #[test]
    fn the_label_is_above_current_in_the_timing_box() {
        let f = Font::load(); let sf = Font::load32();
        assert_eq!(label_text(&Hud { label: "side2: Lotus".into(), ..Default::default() }).as_deref(), Some("side2 Lotus"));
        assert_eq!(label_text(&Hud::default()), None);
        let mut h = sample();
        let (w, bh) = (1920usize, height(1080));
        let pic = |h: &Hud| { let mut c = Canvas::new(w, bh); draw(&mut c, &f, &sf, h, None); c };
        let bare = pic(&h);
        h.label = "side2: Lotus".into(); h.label_rgb = Some((0.9, 0.62, 0.0));
        let lab = pic(&h);
        let l = layout(w as f32, bh as f32);
        let rows = [("CURRENT:", "x".to_string())];
        let t = timing_texts(&f, l.timing, &h, &rows);
        assert_eq!(t[0].0, "side2 Lotus");
        assert!(t[0].1[1] + t[0].1[3] <= t[1].1[1] + 0.5, "the label above CURRENT: {:?} {:?}", t[0].1, t[1].1);
        let [x0, y0, tw, th] = l.timing;
        let orange = (y0 as usize..(y0 + th) as usize).any(|y| (x0 as usize..(x0 + tw) as usize).any(|x| { let p = lab.at(x, y); (p[0] - 0.9).abs() < 0.02 && (p[1] - 0.62).abs() < 0.02 && p[2] < 0.05 }));
        assert!(orange, "the label in the player's colour in the timing box");
        assert!(bare.px != lab.px);
    }

    #[test]
    fn a_frame_of_band_is_cheap() {
        let f = Font::load(); let h = sample();
        let tm = TrackMap::build(&h.line.as_ref().unwrap().0 .0, &h.line.as_ref().unwrap().0 .1);
        let sf = Font::load32();
        for (w, hh) in [(1280usize, 720usize), (1920, 1080)] {
            let mut c = Canvas::new(w, height(hh));
            let t0 = std::time::Instant::now();
            for _ in 0..30 { draw(&mut c, &f, &sf, &h, tm.as_ref()); let _ = c.rgba8(); }
            let ms = t0.elapsed().as_secs_f64() * 1000.0 / 30.0;
            eprintln!("band frame {w}x{hh}: {ms:.2} ms");
            assert!(ms < 40.0);
        }
    }

    #[test]
    fn the_section_name_takes_the_middle_row_in_place_of_the_delta_bar() {
        let f = Font::load(); let sf = Font::load32(); let mut h = sample(); let tm = TrackMap::build(&h.line.as_ref().unwrap().0 .0, &h.line.as_ref().unwrap().0 .1);
        let l = layout(1280.0, 194.0);
        let lit = |c: &Canvas, b: [f32; 4]| (b[1] as usize..(b[1] + b[3]) as usize).filter(|&y| (b[0] as usize..(b[0] + b[2]) as usize).any(|x| { let p = c.at(x, y); p[0].max(p[1]).max(p[2]) > 0.5 })).count();
        h.sec_delta = -0.31;
        let mut bar = Canvas::new(1280, 194); draw(&mut bar, &f, &sf, &h, tm.as_ref());
        h.seg_name = Some("Tiergarten (Animal Park)".into()); h.sec_delta = f64::NAN;
        let mut name = Canvas::new(1280, 194); draw(&mut name, &f, &sf, &h, tm.as_ref());
        assert!(lit(&name, l.mid) > 10, "the name is drawn");
        let cols: Vec<usize> = (l.mid[0] as usize..(l.mid[0] + l.mid[2]) as usize).filter(|&x| (l.mid[1] as usize..(l.mid[1] + l.mid[3]) as usize).any(|y| name.at(x, y)[1] > 0.5)).collect();
        let mid = (cols[0] + cols[cols.len() - 1]) as f32 / 2.0;
        assert!((mid - (l.mid[0] + l.mid[2] / 2.0)).abs() < 12.0, "{mid}");
        assert!((l.mid[1] as usize..(l.mid[1] + l.mid[3]) as usize).any(|y| (l.mid[0] as usize..(l.mid[0] + l.mid[2]) as usize).any(|x| name.at(x, y) != bar.at(x, y))));
    }
}
