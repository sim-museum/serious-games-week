// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::OnceLock;
use std::time::Instant;

pub const BOARD_HALF: f32 = 4.75;
pub const BOARD_DEPTH: f32 = 0.32;
const MOVE_S: f32 = 0.42;
const JUMP_S: f32 = 0.50;
const LIGHT: V3 = [-0.42, -0.55, 0.72];

type V3 = [f32; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-12);
    mul(a, 1.0 / l)
}
fn mix3(a: V3, b: V3, t: f32) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn fract(x: f32) -> f32 {
    x - x.floor()
}
fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(p: V3) -> f32 {
    let mut q = [fract(p[0] * 0.3183099 + 0.1), fract(p[1] * 0.3183099 + 0.1), fract(p[2] * 0.3183099 + 0.1)];
    q = mul(q, 17.0);
    fract(q[0] * q[1] * q[2] * (q[0] + q[1] + q[2]))
}
fn noise(x: V3) -> f32 {
    let i = [x[0].floor(), x[1].floor(), x[2].floor()];
    let mut f = [fract(x[0]), fract(x[1]), fract(x[2])];
    for v in f.iter_mut() {
        *v = *v * *v * (3.0 - 2.0 * *v);
    }
    let h = |dx: f32, dy: f32, dz: f32| hash([i[0] + dx, i[1] + dy, i[2] + dz]);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(
        l(l(h(0., 0., 0.), h(1., 0., 0.), f[0]), l(h(0., 1., 0.), h(1., 1., 0.), f[0]), f[1]),
        l(l(h(0., 0., 1.), h(1., 0., 1.), f[0]), l(h(0., 1., 1.), h(1., 1., 1.), f[0]), f[1]),
        f[2],
    )
}
fn fbm(mut p: V3) -> f32 {
    let (mut a, mut s) = (0.5, 0.0);
    for _ in 0..4 {
        s += a * noise(p);
        p = mul(p, 2.03);
        a *= 0.5;
    }
    s
}
fn wood(p: V3, a: V3, b: V3) -> V3 {
    let g = fbm(p) * 0.6 + 0.4 * noise([p[0], p[1], p[2] * 3.0]);
    let ring = smoothstep(0.2, 0.8, fract(g * 6.0));
    mix3(a, b, 0.6 * ring + 0.4 * fbm(mul(p, 4.0)))
}

fn shade(base: V3, n: V3, p: V3, eye: V3, spec: f32, shin: f32) -> V3 {
    let l = norm(LIGHT);
    let v = norm(sub(eye, p));
    let h = norm(add(l, v));
    let f = norm([0.6, 0.35, 0.55]);
    let d = dot(n, l).max(0.0);
    let ff = dot(n, f).max(0.0);
    let sky = 0.30 + 0.12 * n[2];
    let rim = (1.0 - dot(n, v).max(0.0)).powi(3) * 0.10;
    let k = sky + 0.68 * d + 0.14 * ff;
    let s = spec * dot(n, h).max(0.0).powf(shin) * (0.2 + d);
    [base[0] * (k + rim) + 1.0 * s, base[1] * (k + rim) + 0.96 * s, base[2] * (k + rim) + 0.88 * s]
}

pub struct Mesh {
    pos: Vec<V3>,
    nrm: Vec<V3>,
    idx: Vec<u32>,
}

fn piece_meshes() -> &'static Vec<Mesh> {
    static M: OnceLock<Vec<Mesh>> = OnceLock::new();
    M.get_or_init(|| {
        let d: &[u8] = include_bytes!("../assets/pieces.bin");
        assert_eq!(&d[0..4], b"KP3D");
        let rd32 = |o: usize| u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) as usize;
        let n = rd32(4);
        let mut o = 8;
        let mut out = vec![];
        for _ in 0..n {
            let (nv, ni) = (rd32(o), rd32(o + 4));
            o += 8;
            let mut pos = Vec::with_capacity(nv);
            let mut nrm = Vec::with_capacity(nv);
            for _ in 0..nv {
                let i16at = |q: usize| i16::from_le_bytes([d[q], d[q + 1]]) as f32 / 16384.0;
                pos.push([i16at(o), i16at(o + 2), i16at(o + 4)]);
                let i8at = |q: usize| d[q] as i8 as f32 / 127.0;
                nrm.push(norm([i8at(o + 6), i8at(o + 7), i8at(o + 8)]));
                o += 9;
            }
            let idx: Vec<u32> = (0..ni).map(|k| u16::from_le_bytes([d[o + 2 * k], d[o + 2 * k + 1]]) as u32).collect();
            o += 2 * ni;
            out.push(Mesh { pos, nrm, idx });
        }
        out
    })
}

fn rounded_outline(half: f32, radius: f32) -> Vec<(f32, f32)> {
    let n = 12;
    let mut pts = vec![];
    for (cx, cy, a0) in [(half - radius, half - radius, 0.0f32), (-half + radius, half - radius, 90.0), (-half + radius, -half + radius, 180.0), (half - radius, -half + radius, 270.0)] {
        for k in 0..=n {
            let a = (a0 + 90.0 * k as f32 / n as f32).to_radians();
            pts.push((cx + radius * a.cos(), cy + radius * a.sin()));
        }
    }
    pts
}

fn board_mesh() -> &'static Mesh {
    static M: OnceLock<Mesh> = OnceLock::new();
    M.get_or_init(|| {
        let top = rounded_outline(BOARD_HALF - 0.04, 0.26);
        let mid = rounded_outline(BOARD_HALF, 0.30);
        let n = top.len();
        let (mut pos, mut nrm) = (vec![], vec![]);
        for k in 0..n {
            let (a, b) = (top[k], top[(k + 1) % n]);
            for p in [[0.0, 0.0, 0.0], [a.0, a.1, 0.0], [b.0, b.1, 0.0]] {
                pos.push(p);
                nrm.push([0.0, 0.0, 1.0]);
            }
        }
        for k in 0..n {
            let (a0, b0, a1, b1) = (top[k], top[(k + 1) % n], mid[k], mid[(k + 1) % n]);
            let (nx, ny) = ((a1.0 + b1.0) / 2.0, (a1.1 + b1.1) / 2.0);
            let ln = nx.hypot(ny).max(1e-9);
            let side = [nx / ln, ny / ln, 0.0];
            let ch = [nx / ln * 0.7, ny / ln * 0.7, 0.7];
            let mut quad = |p: V3, q: V3, r: V3, s: V3, nn: V3| {
                for v in [p, q, r, p, r, s] {
                    pos.push(v);
                    nrm.push(nn);
                }
            };
            quad([a0.0, a0.1, 0.0], [a1.0, a1.1, -0.04], [b1.0, b1.1, -0.04], [b0.0, b0.1, 0.0], ch);
            quad([a1.0, a1.1, -0.04], [a1.0, a1.1, -BOARD_DEPTH], [b1.0, b1.1, -BOARD_DEPTH], [b1.0, b1.1, -0.04], side);
        }
        let idx = (0..pos.len() as u32).collect();
        Mesh { pos, nrm, idx }
    })
}

fn kind_of(p: u8) -> usize {
    ((p - 1) % 6) as usize
}
fn is_white(p: u8) -> bool {
    p <= 6
}
const SEED: [f32; 6] = [1.3, 4.1, 6.7, 2.9, 8.2, 9.6];
const HEIGHT: [f32; 6] = [0.79, 1.06, 1.10, 0.88, 1.33, 1.50];
const RADIUS: [f32; 6] = [0.29, 0.30, 0.30, 0.32, 0.34, 0.35];
const WOOD_W: (V3, V3) = ([1.0, 0.80, 0.60], [0.93, 0.70, 0.50]);
const WOOD_B: (V3, V3) = ([0.52, 0.26, 0.14], [0.36, 0.16, 0.08]);

pub fn square_xy(i: usize) -> (f32, f32) {
    ((i & 7) as f32 - 3.5, 3.5 - (i >> 3) as f32)
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn rot_of(p: u8) -> f32 {
    if kind_of(p) != 1 {
        0.0
    } else if is_white(p) {
        -20.0
    } else {
        160.0
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct CellMark {
    pub last: bool,
    pub sel: bool,
    pub heat: f32,
    pub zone: i32,
    pub kind: i32,
    pub book: i32,
    pub bookto: i32,
    pub cand: i32,
    pub cand_rgb: [u8; 3],
    pub has_piece: bool,
    pub pad: u8,
}

#[derive(Clone, Copy, PartialEq)]
pub struct ArrowMark {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub rgba: [u8; 4],
    pub fat: bool,
}

#[derive(Clone, Default, PartialEq)]
pub struct Marks {
    pub cells: Vec<CellMark>,
    pub arrows: Vec<ArrowMark>,
}

fn over(dst: &mut [f32; 4], rgb: V3, a: f32) {
    let a = a.clamp(0.0, 1.0);
    for k in 0..3 {
        dst[k] = dst[k] * (1.0 - a) + rgb[k] * a;
    }
    dst[3] = dst[3] * (1.0 - a) + a;
}

fn rgba8(c: u32) -> (V3, f32) {
    ([(c >> 24 & 255) as f32 / 255.0, (c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0], (c & 255) as f32 / 255.0)
}

fn disc(u: f32, v: f32, cx: f32, cy: f32, r: f32) -> f32 {
    (1.0 - smoothstep(r - 0.012, r + 0.012, (u - cx).hypot(v - cy))).clamp(0.0, 1.0)
}
fn ring(u: f32, v: f32, cx: f32, cy: f32, r: f32, w: f32) -> f32 {
    let d = ((u - cx).hypot(v - cy) - r).abs();
    1.0 - smoothstep(w / 2.0 - 0.012, w / 2.0 + 0.012, d)
}

fn seg_dist(px: f32, py: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = (dx * dx + dy * dy).max(1e-9);
    let t = (((px - a.0) * dx + (py - a.1) * dy) / l2).clamp(0.0, 1.0);
    (px - (a.0 + t * dx)).hypot(py - (a.1 + t * dy))
}

fn tri_contains(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let e = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
    let (d1, d2, d3) = (e(a, b, p), e(b, c, p), e(c, a, p));
    !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
}

fn glyph(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        _ => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
    }
}

impl Marks {
    fn at(&self, px: f32, py: f32, white: bool) -> Option<([f32; 3], f32)> {
        let mut out = [0.0f32; 4];
        let (cx, cy) = (px + 4.0, 4.0 - py);
        if (0.0..8.0).contains(&cx) && (0.0..8.0).contains(&cy) && !self.cells.is_empty() {
            let (c, r) = (cx.floor(), cy.floor());
            let cell = self.cells[(r as usize) * 8 + c as usize];
            let (u, v) = (cx - c - 0.5, cy - r - 0.5);
            if cell.heat > 0.0 {
                over(&mut out, [0.157, 0.667, 0.275], 0.1 + 0.43 * cell.heat.min(1.0));
            } else if cell.heat < 0.0 {
                over(&mut out, [0.863, 0.196, 0.157], 0.1 + 0.43 * (-cell.heat).min(1.0));
            }
            if cell.last {
                let (c, a) = rgba8(0x96b4f578);
                over(&mut out, c, a);
            }
            if cell.sel {
                let (c, a) = rgba8(0x5aa0ff96);
                over(&mut out, c, a);
            }
            if cell.zone > 0 {
                let code = match cell.zone {
                    1 => 0xdc285255,
                    2 => 0x28aa464b,
                    3 => 0x28aa463c,
                    4 => 0xdc283c3c,
                    9 => 0xf0c83270,
                    _ => 0xe6aa1e46,
                };
                let (c, a) = rgba8(code);
                over(&mut out, c, a);
            }
            let book_col = |k: i32| match k {
                1 => [0.247, 0.749, 0.31],
                2 => [0.937, 0.541, 0.11],
                _ => [0.651, 0.31, 0.769],
            };
            if cell.book > 0 && cell.has_piece {
                over(&mut out, book_col(cell.book), 0.92 * ring(u, v, 0.0, 0.0, 0.42, 0.12));
            }
            if cell.bookto > 0 {
                over(&mut out, book_col(cell.bookto), disc(u, v, 0.0, 0.0, 0.12));
            }
            if cell.cand > 0 {
                let o = if white { (0.20, -0.20) } else { (0.20, -0.20) };
                let rgb = [cell.cand_rgb[0] as f32 / 255.0, cell.cand_rgb[1] as f32 / 255.0, cell.cand_rgb[2] as f32 / 255.0];
                over(&mut out, [1.0, 1.0, 1.0], 0.92 * disc(u, v, o.0, o.1, 0.28));
                over(&mut out, rgb, disc(u, v, o.0, o.1, 0.25));
            }
            if cell.kind == 1 {
                over(&mut out, [0.08, 0.08, 0.08], 0.35 * disc(u, v, 0.0, 0.0, 0.15));
            } else if cell.kind >= 2 {
                let col = if cell.kind == 2 { [0.816, 0.251, 0.251] } else { [0.608, 0.302, 0.792] };
                over(&mut out, col, ring(u, v, 0.0, 0.0, 0.42, 0.07));
            }
            if cell.pad > 0 {
                let d = u.abs().max(v.abs());
                let a = (smoothstep(0.35, 0.37, d) * (1.0 - smoothstep(0.44, 0.46, d))) * if cell.pad == 2 { 1.0 } else { 0.43 };
                over(&mut out, [0.118, 0.533, 0.898], a);
            }
        }
        for ar in &self.arrows {
            let (a, b) = (ar.from, ar.to);
            let rgb = [ar.rgba[0] as f32 / 255.0, ar.rgba[1] as f32 / 255.0, ar.rgba[2] as f32 / 255.0];
            let al = ar.rgba[3] as f32 / 255.0;
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let l = dx.hypot(dy).max(1e-6);
            let (ux, uy) = (dx / l, dy / l);
            let headlen = 0.34;
            let base = (b.0 - ux * headlen, b.1 - uy * headlen);
            let w = if ar.fat { 0.13 } else { 0.075 };
            let d = seg_dist(cx, cy, a, base);
            let mut cov = 1.0 - smoothstep(w / 2.0 - 0.012, w / 2.0 + 0.012, d);
            let hw = headlen * 0.55;
            let (l1, l2) = ((base.0 - uy * hw, base.1 + ux * hw), (base.0 + uy * hw, base.1 - ux * hw));
            if tri_contains((cx, cy), l1, l2, b) {
                cov = 1.0;
            }
            if cov > 0.0 {
                over(&mut out, rgb, cov * al);
            }
        }
        let ink = [1.0, 0.965, 0.894];
        let gs = 0.048;
        let (gw, gh) = (5.0 * gs, 7.0 * gs);
        let mut label = |ch: char, mx: f32, my: f32| {
            let (u, v) = ((px - mx) / gs + 2.5, (my - py) / gs + 3.5);
            if u >= 0.0 && v >= 0.0 && u < 5.0 && v < 7.0 {
                let bits = glyph(ch)[v as usize];
                if bits >> (4 - u as usize) & 1 == 1 {
                    over(&mut out, ink, 0.88);
                }
            }
        };
        if py < -4.05 && py > -4.75 && px.abs() < 4.0 {
            let k = ((px + 4.0).floor() as usize).min(7);
            let ch = if white { b"ABCDEFGH"[k] } else { b"HGFEDCBA"[k] } as char;
            label(ch, -3.5 + k as f32, -4.38);
        }
        if px < -4.05 && px > -4.75 && py.abs() < 4.0 {
            let k = ((4.0 - py).floor() as usize).min(7);
            let rank = if white { 8 - k } else { k + 1 };
            label(char::from(b'0' + rank as u8), -4.38, 3.5 - k as f32);
        }
        let _ = (gw, gh);
        if out[3] > 0.0 { Some(([out[0] / out[3], out[1] / out[3], out[2] / out[3]], out[3])) } else { None }
    }
}

#[derive(Clone, Copy)]
pub struct Camera {
    eye: V3,
    fwd: V3,
    right: V3,
    up: V3,
    tx: f32,
    ty: f32,
    w: f32,
    h: f32,
}

impl Camera {
    fn project(&self, p: V3) -> (f32, f32, f32) {
        let d = sub(p, self.eye);
        let z = dot(d, self.fwd);
        let x = dot(d, self.right) / (z * self.tx);
        let y = dot(d, self.up) / (z * self.ty);
        ((x * 0.5 + 0.5) * self.w, (0.5 - y * 0.5) * self.h, z)
    }
    fn ray(&self, sx: f32, sy: f32) -> V3 {
        let nx = 2.0 * sx / self.w - 1.0;
        let ny = 1.0 - 2.0 * sy / self.h;
        norm(add(add(self.fwd, mul(self.right, nx * self.tx)), mul(self.up, ny * self.ty)))
    }
}

#[derive(Clone)]
struct Anim {
    frm: usize,
    to: usize,
    piece: u8,
    landed: u8,
    gone: Vec<(usize, u8)>,
    t0: Instant,
    dur: f32,
    knight: bool,
    held: Option<f32>,
}

impl Anim {
    fn frac(&self) -> f32 {
        self.held.unwrap_or_else(|| (self.t0.elapsed().as_secs_f32() / self.dur).min(1.0))
    }
}

#[derive(Clone)]
struct Drag {
    sq: usize,
    piece: u8,
    at: (f32, f32),
    moved: bool,
    press: (f32, f32),
}

pub struct Scene {
    pub on: bool,
    pub white: bool,
    pub board: [u8; 64],
    shown: [u8; 64],
    pub last: Option<(usize, usize)>,
    anim: Option<Anim>,
    drag: Option<Drag>,
    dropped: Option<(usize, usize)>,
    pub zoom: f32,
    pub yaw: f32,
    pub tilt: f32,
    orbit: Option<(f32, f32, f32, f32)>,
    pub marks: Marks,
    pub dirty: bool,
    layer: std::sync::Mutex<Option<Layer>>,
}

impl Default for Scene {
    fn default() -> Self {
        Scene { on: false, white: true, board: [0; 64], shown: [0; 64], last: None, anim: None, drag: None, dropped: None, zoom: 1.0, yaw: 0.0, tilt: 0.0, orbit: None, marks: Marks::default(), dirty: true, layer: Default::default() }
    }
}

impl Scene {
    pub fn new() -> Scene {
        Scene::default()
    }

    pub fn set_position(&mut self, board: [u8; 64], last: Option<(usize, usize)>, white: bool) {
        if white != self.white {
            self.white = white;
            self.dirty = true;
        }
        if board != self.board || last != self.last {
            self.board = board;
            self.last = last;
            self.notice_change();
            self.dirty = true;
        }
    }

    pub fn set_marks(&mut self, marks: Marks) {
        if marks != self.marks {
            self.marks = marks;
            self.dirty = true;
        }
    }

    fn notice_change(&mut self) {
        let (new, old) = (self.board, self.shown);
        if new == old {
            return;
        }
        self.shown = new;
        let dropped = self.dropped.take();
        let Some((frm, to)) = self.last else {
            self.anim = None;
            return;
        };
        if old[frm] == 0 || new[frm] == old[frm] || new[to] == 0 || dropped == Some((frm, to)) {
            self.anim = None;
            return;
        }
        if (0..64).filter(|&i| old[i] != new[i]).count() > 4 {
            self.anim = None;
            return;
        }
        let gone = (0..64).filter(|&i| old[i] != 0 && i != frm && new[i] != old[i]).map(|i| (i, old[i])).collect();
        let knight = kind_of(old[frm]) == 1;
        self.anim = Some(Anim { frm, to, piece: old[frm], landed: new[to], gone, t0: Instant::now(), dur: if knight { JUMP_S } else { MOVE_S }, knight, held: None });
    }

    pub fn hold_flight(&mut self, t: f32) {
        if let Some(a) = self.anim.as_mut() {
            a.held = Some(t.clamp(0.0, 1.0));
        }
        self.dirty = true;
    }

    pub fn animating(&mut self) -> bool {
        if self.anim.as_ref().is_some_and(|a| a.held.is_none() && a.t0.elapsed().as_secs_f32() > a.dur) {
            self.anim = None;
            self.dirty = true;
        }
        self.anim.is_some()
    }

    pub fn busy(&mut self) -> bool {
        self.animating() || self.drag.as_ref().is_some_and(|d| d.moved) || self.orbit.is_some()
    }

    pub fn orbiting(&self) -> bool {
        self.orbit.is_some()
    }

    pub fn draw_size(&self, w: f32, h: f32) -> (u32, u32) {
        let k = (1500.0 / w.max(h)).min(1.0);
        (((w * k) as u32).max(1), ((h * k) as u32).max(1))
    }

    pub fn skip_anim(&mut self) {
        self.anim = None;
        self.dirty = true;
    }

    pub fn flight_from_to(&self) -> Option<(usize, usize)> {
        self.anim.as_ref().map(|a| (a.frm, a.to))
    }

    pub fn camera(&self, w: f32, h: f32) -> Camera {
        let aspect = w.max(1.0) / h.max(1.0);
        let elev = (57.0 + self.tilt).clamp(20.0, 88.0).to_radians();
        let target = [0.0, if self.white { 0.25 } else { -0.25 }, 0.0];
        let az = (self.yaw + if self.white { 0.0 } else { 180.0 }).to_radians();
        let tyv = (28.0f32.to_radians() / 2.0).tan();
        let build = |dist: f32| {
            let dirv = [az.sin() * elev.cos(), -az.cos() * elev.cos(), elev.sin()];
            let eye = add(target, mul(dirv, dist));
            let fwd = norm(sub(target, eye));
            let right = norm(cross(fwd, [0.0, 0.0, 1.0]));
            let up = cross(right, fwd);
            Camera { eye, fwd, right, up, tx: tyv * aspect, ty: tyv, w: w.max(1.0), h: h.max(1.0) }
        };
        let mut pts = vec![];
        for sx in [-1.0f32, 1.0] {
            for sy in [-1.0f32, 1.0] {
                pts.push([sx * (BOARD_HALF + 0.05), sy * (BOARD_HALF + 0.05), 0.0]);
            }
        }
        for sx in [-1.0f32, 1.0] {
            for sy in [-1.0f32, 1.0] {
                pts.push([sx * 3.5, sy * 3.5, 1.5]);
            }
        }
        let (mut lo, mut hi) = (5.0f32, 80.0f32);
        for _ in 0..40 {
            let mid = (lo + hi) / 2.0;
            let c = build(mid);
            let fits = pts.iter().all(|&p| {
                let d = sub(p, c.eye);
                let z = dot(d, c.fwd);
                if z <= 0.0 {
                    return false;
                }
                let (x, y) = (dot(d, c.right) / (z * c.tx), dot(d, c.up) / (z * c.ty));
                x.abs() <= 0.97 && y.abs() <= 0.95
            });
            if fits {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        build(hi * self.zoom)
    }

    fn plane_point(&self, x: f32, y: f32, w: f32, h: f32, z: f32) -> Option<(f32, f32)> {
        let cam = self.camera(w, h);
        let d = cam.ray(x, y);
        if d[2].abs() < 1e-6 {
            return None;
        }
        let t = (z - cam.eye[2]) / d[2];
        (t > 0.0).then(|| (cam.eye[0] + d[0] * t, cam.eye[1] + d[1] * t))
    }

    pub fn square_at(&self, x: f32, y: f32, w: f32, h: f32) -> Option<usize> {
        let cam = self.camera(w, h);
        let d = cam.ray(x, y);
        let o = cam.eye;
        let (mut best, mut best_t) = (None, 1e9f32);
        for i in 0..64 {
            let p = self.board[i];
            if p == 0 {
                continue;
            }
            let k = kind_of(p);
            let (cx, cy) = square_xy(i);
            let (ox, oy) = (o[0] - cx, o[1] - cy);
            let a = d[0] * d[0] + d[1] * d[1];
            let b = 2.0 * (ox * d[0] + oy * d[1]);
            let c = ox * ox + oy * oy - RADIUS[k] * RADIUS[k];
            let disc = b * b - 4.0 * a * c;
            if a < 1e-9 || disc < 0.0 {
                continue;
            }
            let (t0, t1) = ((-b - disc.sqrt()) / (2.0 * a), (-b + disc.sqrt()) / (2.0 * a));
            for t in [t0, t1] {
                let z = o[2] + d[2] * t;
                if t > 0.0 && (0.0..=HEIGHT[k]).contains(&z) {
                    if t < best_t {
                        best = Some(i);
                        best_t = t;
                    }
                    break;
                }
            }
        }
        if best.is_some() {
            return best;
        }
        let (px, py) = self.plane_point(x, y, w, h, 0.0)?;
        let (c, r) = ((px + 4.0).floor(), (4.0 - py).floor());
        ((0.0..8.0).contains(&c) && (0.0..8.0).contains(&r)).then(|| r as usize * 8 + c as usize)
    }

    pub fn pixel_of(&self, sq: usize, z: f32, w: f32, h: f32) -> (f32, f32) {
        let (x, y) = square_xy(sq);
        let (sx, sy, _) = self.camera(w, h).project([x, y, z]);
        (sx, sy)
    }

    pub fn press(&mut self, x: f32, y: f32, w: f32, h: f32) -> Option<usize> {
        let sq = self.square_at(x, y, w, h)?;
        self.drag = None;
        self.drag = Some(Drag { sq, piece: self.board[sq], at: square_xy(sq), moved: false, press: (x, y) });
        Some(sq)
    }

    pub fn keep_carry(&mut self, selected: bool) {
        if !selected || self.drag.as_ref().is_some_and(|d| d.piece == 0) {
            self.drag = None;
        }
    }

    pub fn mouse_move(&mut self, x: f32, y: f32, w: f32, h: f32, left: bool, right: bool) {
        if let (Some((x0, y0, yaw0, tilt0)), true) = (self.orbit, right) {
            self.yaw = (yaw0 + (x - x0) * 0.25).clamp(-60.0, 60.0);
            self.tilt = (tilt0 - (y - y0) * 0.2).clamp(-30.0, 28.0);
            self.dirty = true;
            return;
        }
        if let (Some(d), true) = (self.drag.clone(), left) {
            if !d.moved && (x - d.press.0).abs() + (y - d.press.1).abs() < 6.0 {
                return;
            }
            if let Some(p) = self.plane_point(x, y, w, h, 0.35) {
                if let Some(d) = self.drag.as_mut() {
                    d.at = p;
                    d.moved = true;
                }
                self.dirty = true;
            }
        }
    }

    pub fn release(&mut self, x: f32, y: f32, w: f32, h: f32) -> Option<(usize, usize)> {
        let d = self.drag.take()?;
        self.dirty = true;
        if !d.moved {
            return None;
        }
        let (px, py) = self.plane_point(x, y, w, h, 0.35)?;
        let (c, r) = ((px + 4.0).floor(), (4.0 - py).floor());
        if (0.0..8.0).contains(&c) && (0.0..8.0).contains(&r) {
            let t = r as usize * 8 + c as usize;
            if t != d.sq {
                self.dropped = Some((d.sq, t));
                return Some((d.sq, t));
            }
        }
        None
    }

    pub fn cancel_drop(&mut self) {
        self.dropped = None;
    }

    pub fn right_press(&mut self, x: f32, y: f32) {
        self.orbit = Some((x, y, self.yaw, self.tilt));
    }
    pub fn right_release(&mut self) {
        self.orbit = None;
        self.dirty = true;
    }
    pub fn reset_view(&mut self) {
        self.zoom = 1.0;
        self.yaw = 0.0;
        self.tilt = 0.0;
        self.dirty = true;
    }
    pub fn wheel(&mut self, delta: f32) {
        self.zoom = (self.zoom * if delta > 0.0 { 0.9 } else { 1.0 / 0.9 }).clamp(0.45, 1.0);
        self.dirty = true;
    }

    fn placed(&self) -> Vec<(u8, f32, f32, f32, f32)> {
        let mut out = vec![];
        let t = self.anim.as_ref().map_or(1.0, |a| a.frac());
        for i in 0..64 {
            let p = self.board[i];
            if self.anim.as_ref().is_some_and(|a| a.to == i) {
                continue;
            }
            if self.drag.as_ref().is_some_and(|d| d.moved && d.sq == i) {
                continue;
            }
            if p != 0 {
                let (x, y) = square_xy(i);
                out.push((p, x, y, 0.0, 1.0));
            }
        }
        if let Some(a) = &self.anim {
            for &(i, p) in &a.gone {
                let (x, y) = square_xy(i);
                let alpha = ((1.0 - t) / 0.15).clamp(0.0, 1.0);
                if alpha > 0.0 {
                    out.push((p, x, y, 0.0, alpha));
                }
            }
            let ((x0, y0), (x1, y1)) = (square_xy(a.frm), square_xy(a.to));
            let e = ease(t);
            let dist = (x1 - x0).hypot(y1 - y0);
            let lift = (if a.knight { 0.55 } else { (0.18 + 0.06 * dist).min(0.45) }) * (std::f32::consts::PI * t).sin();
            let p = if t < 1.0 { a.piece } else { a.landed };
            out.push((p, x0 + (x1 - x0) * e, y0 + (y1 - y0) * e, lift, 1.0));
        }
        if let Some(d) = &self.drag {
            if d.moved {
                out.push((d.piece, d.at.0, d.at.1, 0.35, 1.0));
            }
        }
        out
    }

    pub fn render(&self, w: u32, h: u32, ss: u32) -> Vec<u8> {
        render_scene(self, w.max(1), h.max(1), ss.clamp(1, 3))
    }
}

struct Inst {
    mesh: &'static Mesh,
    board: bool,
    t: V3,
    cs: (f32, f32),
    wood: (V3, V3),
    seed: f32,
    bake: usize,
    scr: Vec<(f32, f32, f32)>,
    yrange: (f32, f32),
}

impl Inst {
    fn world(&self, p: V3) -> V3 {
        [self.cs.0 * p[0] - self.cs.1 * p[1] + self.t[0], self.cs.1 * p[0] + self.cs.0 * p[1] + self.t[1], p[2] + self.t[2]]
    }
    fn world_dir(&self, n: V3) -> V3 {
        [self.cs.0 * n[0] - self.cs.1 * n[1], self.cs.1 * n[0] + self.cs.0 * n[1], n[2]]
    }
}

struct Shadow {
    x: f32,
    y: f32,
    rx: f32,
    ry: f32,
    strength: f32,
}

struct Layer {
    key: LayerKey,
    col: Vec<[f32; 4]>,
    depth: Vec<f32>,
}

#[derive(PartialEq)]
struct LayerKey {
    size: (usize, usize),
    cam: [f32; 15],
    white: bool,
    marks: u64,
}

fn marks_print(m: &Marks) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut put = |v: u64| {
        h = (h ^ v).wrapping_mul(0x100_0000_01b3);
    };
    for c in &m.cells {
        put(c.last as u64 | (c.sel as u64) << 1 | (c.has_piece as u64) << 2 | (c.pad as u64) << 3);
        put(c.heat.to_bits() as u64);
        for v in [c.zone, c.kind, c.book, c.bookto, c.cand] {
            put(v as u32 as u64);
        }
        put(u32::from_le_bytes([c.cand_rgb[0], c.cand_rgb[1], c.cand_rgb[2], 0]) as u64);
    }
    for a in &m.arrows {
        for v in [a.from.0, a.from.1, a.to.0, a.to.1] {
            put(v.to_bits() as u64);
        }
        put(u32::from_le_bytes(a.rgba) as u64 | (a.fat as u64) << 32);
    }
    h
}

fn threads() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get()).min(32)
}

fn project_all(cam: &Camera, insts: &mut [Inst]) {
    for i in insts.iter_mut() {
        let scr: Vec<(f32, f32, f32)> = i
            .mesh
            .pos
            .iter()
            .map(|&p| {
                let (sx, sy, z) = cam.project(i.world(p));
                (sx, sy, if z > 0.05 { 1.0 / z } else { 0.0 })
            })
            .collect();
        i.yrange = scr.iter().fold((f32::MAX, f32::MIN), |r, v| (r.0.min(v.1), r.1.max(v.1)));
        i.scr = scr;
    }
}

fn par_chunks<T: Send, F: Fn(usize, &mut [T]) + Sync>(buf: &mut [T], row_len: usize, rows: usize, f: F) {
    let it = std::sync::Mutex::new(buf.chunks_mut(rows * row_len).enumerate());
    let f = &f;
    let it = &it;
    std::thread::scope(|s| {
        for _ in 0..threads() {
            s.spawn(move || loop {
                let next = it.lock().unwrap_or_else(|e| e.into_inner()).next();
                match next {
                    Some((i, c)) => f(i * rows, c),
                    None => break,
                }
            });
        }
    });
}

fn raster(insts: &[Inst], depth: &mut [f32], ids: &mut [u32], bw: usize, bh: usize, init: Option<&[f32]>) {
    let rows_per = bh.div_ceil(threads() * 3).max(1);
    let dptr = SendPtr(depth.as_mut_ptr());
    par_chunks(ids, bw, rows_per, |lo, ic| {
        let n = ic.len();
        let dc = unsafe { std::slice::from_raw_parts_mut(dptr.get().add(lo * bw), n) };
        ic.fill(u32::MAX);
        if let Some(d0) = init {
            dc.copy_from_slice(&d0[lo * bw..lo * bw + n]);
        }
        raster_band(insts, dc, ic, bw, lo, lo + n / bw);
    });
}

#[derive(Clone, Copy)]
struct SendPtr(*mut f32);
unsafe impl Send for SendPtr {}
unsafe impl Sync for SendPtr {}
impl SendPtr {
    fn get(self) -> *mut f32 {
        self.0
    }
}

fn raster_band(insts: &[Inst], depth: &mut [f32], ids: &mut [u32], bw: usize, lo: usize, hi: usize) {
    let (flo, fhi) = (lo as f32, hi as f32);
    for (n, inst) in insts.iter().enumerate() {
        if inst.yrange.1 < flo || inst.yrange.0 >= fhi {
            continue;
        }
        for (t, tri) in inst.mesh.idx.chunks_exact(3).enumerate() {
            let (a, b, c) = (inst.scr[tri[0] as usize], inst.scr[tri[1] as usize], inst.scr[tri[2] as usize]);
            if a.1.max(b.1).max(c.1) < flo || a.1.min(b.1).min(c.1) >= fhi {
                continue;
            }
            if a.2 == 0.0 || b.2 == 0.0 || c.2 == 0.0 {
                continue;
            }
            let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
            if area.abs() < 1e-9 {
                continue;
            }
            let x0 = a.0.min(b.0).min(c.0).floor().max(0.0) as usize;
            let x1 = (a.0.max(b.0).max(c.0).ceil().min(bw as f32 - 1.0)).max(0.0) as usize;
            if a.0.max(b.0).max(c.0) < 0.0 || a.0.min(b.0).min(c.0) > bw as f32 {
                continue;
            }
            let y0 = (a.1.min(b.1).min(c.1).floor().max(0.0) as usize).max(lo);
            let y1 = (a.1.max(b.1).max(c.1).ceil().max(0.0) as usize).min(hi - 1);
            let inv = 1.0 / area;
            let id = (n as u32) << 24 | t as u32;
            for y in y0..=y1 {
                let py = y as f32 + 0.5;
                let row = (y - lo) * bw;
                for x in x0..=x1 {
                    let px = x as f32 + 0.5;
                    let l0 = ((b.0 - px) * (c.1 - py) - (b.1 - py) * (c.0 - px)) * inv;
                    let l1 = ((c.0 - px) * (a.1 - py) - (c.1 - py) * (a.0 - px)) * inv;
                    let l2 = 1.0 - l0 - l1;
                    if l0 < 0.0 || l1 < 0.0 || l2 < 0.0 {
                        continue;
                    }
                    let d = l0 * a.2 + l1 * b.2 + l2 * c.2;
                    if d > depth[row + x] {
                        depth[row + x] = d;
                        ids[row + x] = id;
                    }
                }
            }
        }
    }
}

fn shade_rows<F: Fn(usize, usize) -> [f32; 4] + Sync>(w: usize, h: usize, f: F) -> Vec<[f32; 4]> {
    let mut out = vec![[0.0f32; 4]; w * h];
    par_chunks(&mut out, w, 4, |y0, chunk| {
        for (r, row) in chunk.chunks_mut(w).enumerate() {
            for (x, px) in row.iter_mut().enumerate() {
                *px = f(x, y0 + r);
            }
        }
    });
    out
}

fn render_scene(sc: &Scene, w: u32, h: u32, ss: u32) -> Vec<u8> {
    warm_textures();
    let (bw, bh) = ((w * ss) as usize, (h * ss) as usize);
    let cam = sc.camera(bw as f32, bh as f32);
    let timing = std::env::var_os("B3D_T").is_some();
    let t0 = Instant::now();
    let key = LayerKey {
        size: (bw, bh),
        cam: [
            cam.eye[0], cam.eye[1], cam.eye[2], cam.fwd[0], cam.fwd[1], cam.fwd[2], cam.right[0], cam.right[1], cam.right[2], cam.up[0], cam.up[1], cam.up[2], cam.tx, cam.ty, 0.0,
        ],
        white: sc.white,
        marks: marks_print(&sc.marks),
    };
    let mut slot = sc.layer.lock().unwrap_or_else(|e| e.into_inner());
    if slot.as_ref().is_none_or(|l| l.key != key) {
        if ss == 1 {
            warm_textures();
        }
        let mut b = [Inst { mesh: board_mesh(), board: true, t: [0.0; 3], cs: (1.0, 0.0), wood: (WOOD_W.0, WOOD_W.1), seed: 0.0, bake: 0, scr: vec![], yrange: (0.0, 0.0) }];
        project_all(&cam, &mut b);
        let mut depth = vec![0.0f32; bw * bh];
        let mut ids = vec![0u32; bw * bh];
        raster(&b, &mut depth, &mut ids, bw, bh, None);
        let ctx = ShadeCtx { cam, insts: &b, shadows: &[], marks: &sc.marks, white: sc.white, ids: &ids, bw, ss: 1, layer: None, baked: false, fades: &[], fade_alpha: &[], fade_ids: &[], fast: ss == 1 };
        let col = shade_rows(bw, bh, |x, y| ctx.layer_sample(x, y));
        *slot = Some(Layer { key, col, depth });
    }
    let layer = slot.as_ref().expect("layer");
    let t1 = Instant::now();
    let placed = sc.placed();
    let mut insts: Vec<Inst> = vec![];
    let mut fades: Vec<Inst> = vec![];
    let mut fade_alpha: Vec<f32> = vec![];
    let mut shadows = vec![];
    let (sx, sy) = (-LIGHT[0] * 0.16, -LIGHT[1] * 0.16);
    for &(p, x, y, z, alpha) in &placed {
        let k = kind_of(p);
        let (cs, sn) = rot_of(p).to_radians().cos_sin();
        let list = if alpha < 1.0 {
            fade_alpha.push(alpha);
            &mut fades
        } else {
            &mut insts
        };
        list.push(Inst {
            mesh: &piece_meshes()[k],
            board: false,
            t: [x, y, z],
            cs: (cs, sn),
            wood: if is_white(p) { WOOD_W } else { WOOD_B },
            seed: SEED[k] + if is_white(p) { 0.0 } else { 5.3 },
            bake: k * 2 + usize::from(!is_white(p)),
            scr: vec![],
            yrange: (0.0, 0.0),
        });
        let r = RADIUS[k] * (1.55 + 0.5 * z);
        shadows.push(Shadow { x: x + sx * (1.0 + z), y: y + sy * (1.0 + z), rx: r, ry: r * 1.05, strength: 0.42 * alpha / (1.0 + 1.8 * z) });
    }
    project_all(&cam, &mut insts);
    let mut depth = vec![0.0f32; bw * bh];
    let mut ids = vec![0u32; bw * bh];
    raster(&insts, &mut depth, &mut ids, bw, bh, Some(&layer.depth));
    let mut fade_ids: Vec<u32> = vec![];
    if !fades.is_empty() {
        project_all(&cam, &mut fades);
        fade_ids = vec![0u32; bw * bh];
        raster(&fades, &mut depth, &mut fade_ids, bw, bh, None);
    }
    let t2 = Instant::now();
    let ctx = ShadeCtx { cam, insts: &insts, shadows: &shadows, marks: &sc.marks, white: sc.white, ids: &ids, bw, ss: ss as usize, layer: Some(layer), baked: ss == 1, fades: &fades, fade_alpha: &fade_alpha, fade_ids: &fade_ids, fast: false };
    let mut out = vec![0u8; (w * h * 4) as usize];
    par_chunks(&mut out, w as usize * 4, 4, |y0, chunk| {
        let n = (ctx.ss * ctx.ss) as f32;
        for (r, row) in chunk.chunks_exact_mut(w as usize * 4).enumerate() {
            for (x, o) in row.chunks_exact_mut(4).enumerate() {
                let mut acc = [0.0f32; 3];
                for sy in 0..ctx.ss {
                    for sx in 0..ctx.ss {
                        let c = ctx.sample(x * ctx.ss + sx, (y0 + r) * ctx.ss + sy);
                        for k in 0..3 {
                            acc[k] += c[k];
                        }
                    }
                }
                o[3] = 255;
                for k in 0..3 {
                    o[k] = ((acc[k] / n).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                }
            }
        }
    });
    if timing {
        eprintln!("layer {:?} pieces-raster {:?} shade {:?}", t1 - t0, t2 - t1, t2.elapsed());
    }
    out
}

trait CosSin {
    fn cos_sin(self) -> (f32, f32);
}
impl CosSin for f32 {
    fn cos_sin(self) -> (f32, f32) {
        (self.cos(), self.sin())
    }
}

struct ShadeCtx<'a> {
    cam: Camera,
    insts: &'a [Inst],
    shadows: &'a [Shadow],
    marks: &'a Marks,
    white: bool,
    ids: &'a [u32],
    bw: usize,
    ss: usize,
    layer: Option<&'a Layer>,
    baked: bool,
    fades: &'a [Inst],
    fade_alpha: &'a [f32],
    fade_ids: &'a [u32],
    fast: bool,
}

struct Hit<'a> {
    inst: &'a Inst,
    o: V3,
    n: V3,
    p: V3,
    m: [f32; 3],
    vi: [usize; 3],
}

fn piece_base(wood: (V3, V3), seed: f32, o: V3) -> V3 {
    let q = [o[0] + seed, o[1] + seed * 1.7, o[2]];
    let r = q[0].hypot(q[1]) * 22.0 + fbm([q[0] * 4.0, q[1] * 4.0, q[2] * 0.7]) * 3.0;
    let ring = smoothstep(0.15, 0.5, fract(r)) * smoothstep(1.0, 0.6, fract(r));
    let fine = fbm([q[0] * 60.0, q[1] * 60.0, q[2] * 3.0]);
    let streak = noise([q[1].atan2(q[0]) * 6.0, q[0].hypot(q[1]) * 30.0, q[2] * 1.5]);
    mix3(wood.0, wood.1, (0.2 * ring + 0.45 * fine + 0.35 * streak).clamp(0.0, 1.0))
}

fn baked_wood() -> &'static Vec<Vec<V3>> {
    static B: OnceLock<Vec<Vec<V3>>> = OnceLock::new();
    B.get_or_init(|| {
        let meshes = piece_meshes();
        std::thread::scope(|s| {
            let hs: Vec<_> = (0..12)
                .map(|i| {
                    s.spawn(move || {
                        let (k, black) = (i / 2, i % 2 == 1);
                        let (wood, seed) = if black { (WOOD_B, SEED[k] + 5.3) } else { (WOOD_W, SEED[k]) };
                        meshes[k].pos.iter().map(|&o| piece_base(wood, seed, o)).collect::<Vec<V3>>()
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().expect("bake")).collect()
        })
    })
}

impl ShadeCtx<'_> {
    fn surface(&self, id: u32, px: f32, py: f32) -> Hit<'_> {
        self.surface_in(self.insts, id, px, py)
    }

    fn surface_in<'s>(&'s self, insts: &'s [Inst], id: u32, px: f32, py: f32) -> Hit<'s> {
        let inst = &insts[(id >> 24) as usize];
        let t = (id & 0xFF_FFFF) as usize;
        let tri = &inst.mesh.idx[t * 3..t * 3 + 3];
        let (a, b, c) = (inst.scr[tri[0] as usize], inst.scr[tri[1] as usize], inst.scr[tri[2] as usize]);
        let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        let l0 = ((b.0 - px) * (c.1 - py) - (b.1 - py) * (c.0 - px)) / area;
        let l1 = ((c.0 - px) * (a.1 - py) - (c.1 - py) * (a.0 - px)) / area;
        let l2 = 1.0 - l0 - l1;
        let (m0, m1, m2) = (l0 * a.2, l1 * b.2, l2 * c.2);
        let s = (m0 + m1 + m2).max(1e-12);
        let (m0, m1, m2) = (m0 / s, m1 / s, m2 / s);
        let mix = |u: V3, v: V3, w: V3| [u[0] * m0 + v[0] * m1 + w[0] * m2, u[1] * m0 + v[1] * m1 + w[1] * m2, u[2] * m0 + v[2] * m1 + w[2] * m2];
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let o = mix(inst.mesh.pos[i0], inst.mesh.pos[i1], inst.mesh.pos[i2]);
        let mut n = norm(inst.world_dir(mix(inst.mesh.nrm[i0], inst.mesh.nrm[i1], inst.mesh.nrm[i2])));
        if area > 0.0 {
            n = mul(n, -1.0);
        }
        Hit { inst, o, n, p: inst.world(o), m: [m0, m1, m2], vi: [i0, i1, i2] }
    }

    fn layer_sample(&self, x: usize, y: usize) -> [f32; 4] {
        let id = self.ids[y * self.bw + x];
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        if id == u32::MAX {
            let c = self.table(px, py);
            return [c[0], c[1], c[2], 0.0];
        }
        let Hit { n, p, .. } = self.surface(id, px, py);
        let c = self.board_colour(p, n, self.cam.eye);
        let top = p[2] > -0.0001 && p[0].abs() < BOARD_HALF && p[1].abs() < BOARD_HALF;
        [c[0], c[1], c[2], if top { 1.0 } else { 0.0 }]
    }

    fn sample(&self, x: usize, y: usize) -> V3 {
        let under = self.sample_opaque(x, y);
        let fid = self.fade_ids.get(y * self.bw + x).copied().unwrap_or(u32::MAX);
        if fid == u32::MAX {
            return under;
        }
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let alpha = self.fade_alpha[(fid >> 24) as usize];
        let Hit { inst, o, n, p, m, vi } = self.surface_in(self.fades, fid, px, py);
        let c = self.piece_colour(inst, o, n, p, m, vi);
        mix3(under, c, alpha)
    }

    fn piece_colour(&self, inst: &Inst, o: V3, n: V3, p: V3, m: [f32; 3], vi: [usize; 3]) -> V3 {
        let eye = self.cam.eye;
        if self.baked {
            let b = &baked_wood()[inst.bake];
            let (u, v, w) = (b[vi[0]], b[vi[1]], b[vi[2]]);
            let base = [u[0] * m[0] + v[0] * m[1] + w[0] * m[2], u[1] * m[0] + v[1] * m[1] + w[1] * m[2], u[2] * m[0] + v[2] * m[1] + w[2] * m[2]];
            return shade(base, n, p, eye, 0.65, 70.0);
        }
        shade(piece_base(inst.wood, inst.seed, o), n, p, eye, 0.65, 70.0)
    }

    fn sample_opaque(&self, x: usize, y: usize) -> V3 {
        let id = self.ids[y * self.bw + x];
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        if id == u32::MAX {
            let l = self.layer.expect("layer").col[y * self.bw + x];
            let mut c = [l[0], l[1], l[2]];
            if l[3] > 0.5 && !self.shadows.is_empty() {
                let d = self.cam.ray(px, py);
                let t = -self.cam.eye[2] / d[2];
                let (wx, wy) = (self.cam.eye[0] + d[0] * t, self.cam.eye[1] + d[1] * t);
                for s in self.shadows {
                    let (u, v) = ((wx - s.x) / s.rx, (wy - s.y) / s.ry);
                    let d2 = u * u + v * v;
                    if d2 < 1.0 {
                        let a = s.strength * (1.0 - smoothstep(0.25, 1.0, d2.sqrt()));
                        c = mix3(c, [0.06, 0.04, 0.02], a);
                    }
                }
            }
            return c;
        }
        let Hit { inst, o, n, p, m, vi } = self.surface(id, px, py);
        self.piece_colour(inst, o, n, p, m, vi)
    }

    fn table(&self, px: f32, py: f32) -> V3 {
        let d = self.cam.ray(px, py);
        if d[2] >= -1e-4 {
            return [0.17, 0.2, 0.25];
        }
        let t = (-BOARD_DEPTH - self.cam.eye[2]) / d[2];
        let (x, y) = (self.cam.eye[0] + d[0] * t, self.cam.eye[1] + d[1] * t);
        let n = if self.fast { table_tex().at(x, y) } else { table_noise(x, y) };
        let fade = 1.0 - smoothstep(6.0, 22.0, x.hypot(y));
        mul(mix3([0.17, 0.20, 0.25], [0.28, 0.32, 0.38], n), 0.55 + 0.45 * fade)
    }

    fn board_colour(&self, p: V3, n: V3, eye: V3) -> V3 {
        let (spec, base);
        if p[2] < -0.005 {
            base = mul(wood([p[0] * 0.6 + p[1] * 0.6, p[2] * 30.0, 2.0], [0.80, 0.56, 0.32], [0.70, 0.46, 0.24]), 0.9);
            spec = 0.18;
        } else {
            base = if self.fast && p[0].abs() < TEX_HALF && p[1].abs() < TEX_HALF { board_tex().at(p[0], p[1]) } else { top_albedo(p[0], p[1]) };
            spec = if p[0].abs() < 4.0 && p[1].abs() < 4.0 { 0.22 } else { 0.18 };
        }
        let mut c = shade(base, n, p, eye, spec, 30.0);
        if p[2] > -0.0001 && p[0].abs() < BOARD_HALF && p[1].abs() < BOARD_HALF {
            let (vx, vy) = if self.white { (p[0], p[1]) } else { (-p[0], -p[1]) };
            if let Some((rgb, a)) = self.marks.at(vx, vy, self.white) {
                c = mix3(c, rgb, a);
            }
        }
        c
    }
}

fn top_albedo(x: f32, y: f32) -> V3 {
    if x.abs() < 4.0 && y.abs() < 4.0 {
        let (cx, cy) = ((x + 4.0).floor(), (y + 4.0).floor());
        let dark = (cx + cy).rem_euclid(2.0) < 0.5;
        let q = [x, y, cx * 7.0 + cy * 13.0];
        let b = if dark {
            wood([q[0] * 0.35, q[1] * 7.0, q[2]], [0.80, 0.55, 0.32], [0.72, 0.47, 0.26])
        } else {
            wood([q[0] * 7.0, q[1] * 0.35, q[2]], [1.00, 0.86, 0.66], [0.95, 0.79, 0.58])
        };
        let (fx, fy) = (fract(x + 4.0), fract(y + 4.0));
        let e = fx.min(1.0 - fx).min(fy.min(1.0 - fy));
        mul(b, 0.82 + 0.18 * smoothstep(0.0, 0.012, e))
    } else if x.abs().max(y.abs()) < 4.06 {
        [0.36, 0.22, 0.12]
    } else {
        let along = y.abs() > x.abs();
        let q = if along { [x * 0.25, y * 5.0, 3.0] } else { [x * 5.0, y * 0.25, 5.0] };
        wood(q, [0.93, 0.68, 0.42], [0.85, 0.60, 0.35])
    }
}

fn table_noise(x: f32, y: f32) -> f32 {
    fbm([x * 0.35, y * 0.35, 1.0]) * 0.5 + fbm([x * 3.0, y * 3.0, 2.0]) * 0.15
}

const TEX_HALF: f32 = BOARD_HALF;
const BOARD_TEX_PX: f32 = 192.0;
const TABLE_HALF: f32 = 24.0;
const TABLE_TEX_PX: f32 = 32.0;

struct Tex<T> {
    n: usize,
    half: f32,
    px: f32,
    data: Vec<T>,
}

impl<T: Copy + Send + Sync + Default> Tex<T> {
    fn bake<F: Fn(f32, f32) -> T + Sync>(half: f32, px: f32, f: F) -> Tex<T> {
        let n = (half * 2.0 * px) as usize + 2;
        let mut data = vec![T::default(); n * n];
        par_chunks(&mut data, n, 4, |y0, chunk| {
            for (r, row) in chunk.chunks_mut(n).enumerate() {
                let y = (y0 + r) as f32 / px - half;
                for (x, o) in row.iter_mut().enumerate() {
                    *o = f(x as f32 / px - half, y);
                }
            }
        });
        Tex { n, half, px, data }
    }
    fn cell(&self, x: f32, y: f32) -> ([T; 4], f32, f32) {
        let (u, v) = (((x + self.half) * self.px).max(0.0), ((y + self.half) * self.px).max(0.0));
        let (i, j) = ((u as usize).min(self.n - 2), (v as usize).min(self.n - 2));
        let (fu, fv) = (u - i as f32, v - j as f32);
        let k = j * self.n + i;
        ([self.data[k], self.data[k + 1], self.data[k + self.n], self.data[k + self.n + 1]], fu.min(1.0), fv.min(1.0))
    }
}

impl Tex<[u8; 4]> {
    fn at(&self, x: f32, y: f32) -> V3 {
        let (c, fu, fv) = self.cell(x, y);
        let mut o = [0.0f32; 3];
        for k in 0..3 {
            let (a, b) = (c[0][k] as f32 + (c[1][k] as f32 - c[0][k] as f32) * fu, c[2][k] as f32 + (c[3][k] as f32 - c[2][k] as f32) * fu);
            o[k] = (a + (b - a) * fv) / 255.0;
        }
        o
    }
}

impl Tex<f32> {
    fn at(&self, x: f32, y: f32) -> f32 {
        if x.abs() >= self.half - 0.1 || y.abs() >= self.half - 0.1 {
            return table_noise(x, y);
        }
        let (c, fu, fv) = self.cell(x, y);
        let (a, b) = (c[0] + (c[1] - c[0]) * fu, c[2] + (c[3] - c[2]) * fu);
        a + (b - a) * fv
    }
}

fn board_tex() -> &'static Tex<[u8; 4]> {
    static T: OnceLock<Tex<[u8; 4]>> = OnceLock::new();
    T.get_or_init(|| {
        Tex::bake(TEX_HALF, BOARD_TEX_PX, |x, y| {
            let c = top_albedo(x, y);
            [(c[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8, (c[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8, (c[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8, 255]
        })
    })
}

fn table_tex() -> &'static Tex<f32> {
    static T: OnceLock<Tex<f32>> = OnceLock::new();
    T.get_or_init(|| Tex::bake(TABLE_HALF, TABLE_TEX_PX, table_noise))
}

pub fn warm_textures() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        std::thread::spawn(|| {
            board_tex();
            table_tex();
        });
    });
}
