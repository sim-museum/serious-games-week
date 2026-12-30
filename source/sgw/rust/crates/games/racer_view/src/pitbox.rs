// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::hud::{Canvas, Font, Rgb};
use crate::live::Ground;
use crate::meshbuild::Part;
use racer_sim::world::StallMark;

pub const LIFT: f64 = 0.035;
pub const LINE_W: f64 = 0.12;
pub const CORNER: (f64, f64) = (0.7, 0.22);
pub const ENTRY_BAR: f64 = 0.35;
pub const YELLOW: Rgb = (0.98, 0.82, 0.12);
pub const WHITE: Rgb = (0.90, 0.90, 0.88);
pub const POST: Rgb = (0.32, 0.32, 0.33);
pub const NO_COLOUR: Rgb = (0.45, 0.52, 0.62);
pub const POST_HALF: f64 = 0.045;

pub struct Piece { pub part: Part, pub tex: Option<(u32, u32, Vec<u8>)> }

pub fn who(m: &StallMark, you: &str, you_rgb: Option<Rgb>) -> (String, Rgb) {
    let name = if !m.name.is_empty() { m.name.clone() } else if m.mine && !you.is_empty() { you.to_string() } else if m.mine { "YOUR BOX".into() } else { format!("Driver {}", m.id) };
    let rgb = iq_sgwplay::seats::colour_rgb(&m.colour).map(|c| (c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0))
        .or(if m.mine { you_rgb } else { None }).unwrap_or(NO_COLOUR);
    (name, rgb)
}

fn lin(c: Rgb) -> [f32; 3] { let f = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }; [f(c.0), f(c.1), f(c.2)] }

fn ground_pt(m: &StallMark, g: Option<&dyn Ground>, a: f64, b: f64, lift: f64) -> [f32; 3] {
    let (x, z) = m.at(a, b);
    let y = g.and_then(|g| g.height(x, z, m.c[1] + 0.6)).filter(|h| (h - m.c[1]).abs() < 1.5).unwrap_or(m.c[1]);
    [x as f32, (y + lift) as f32, -(z as f32)]
}

fn quad(p: &mut Part, v: [[f32; 3]; 4], uv: [[f32; 2]; 4], n: [f32; 3], col: [f32; 3]) {
    let cr = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| { let (u, w) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]] };
    let k = cr(v[0], v[1], v[2]);
    let order: [usize; 6] = if k[0] * n[0] + k[1] * n[1] + k[2] * n[2] >= 0.0 { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] };
    for i in order { p.pos.push(v[i]); p.nrm.push(n); p.uv.push(uv[i]); p.col.push(col); }
}

fn strip(p: &mut Part, m: &StallMark, g: Option<&dyn Ground>, (a0, b0): (f64, f64), (a1, b1): (f64, f64), w: f64, col: [f32; 3]) {
    let l = ((a1 - a0).powi(2) + (b1 - b0).powi(2)).sqrt().max(1e-6);
    let (ua, ub) = ((a1 - a0) / l, (b1 - b0) / l);
    let (na, nb) = (-ub * w / 2.0, ua * w / 2.0);
    let n = (l / 0.5).ceil().max(1.0) as usize;
    for i in 0..n {
        let (t0, t1) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
        let (pa, pb) = (a0 + (a1 - a0) * t0, b0 + (b1 - b0) * t0);
        let (qa, qb) = (a0 + (a1 - a0) * t1, b0 + (b1 - b0) * t1);
        let v = [ground_pt(m, g, pa - na, pb - nb, LIFT), ground_pt(m, g, qa - na, qb - nb, LIFT), ground_pt(m, g, qa + na, qb + nb, LIFT), ground_pt(m, g, pa + na, pb + nb, LIFT)];
        quad(p, v, [[0.0; 2]; 4], [0.0, 1.0, 0.0], col);
    }
}

pub fn paint(m: &StallMark, rgb: Rgb, g: Option<&dyn Ground>) -> Part {
    let mut p = Part::default();
    let (hl, hw) = (m.len / 2.0, m.wid / 2.0);
    let line = lin(if m.mine { YELLOW } else { WHITE });
    let colour = lin(rgb);
    let e = LINE_W / 2.0;
    strip(&mut p, m, g, (-hl - e, -hw), (hl + e, -hw), LINE_W, line);
    strip(&mut p, m, g, (-hl - e, hw), (hl + e, hw), LINE_W, line);
    strip(&mut p, m, g, (-hl, -hw), (-hl, hw), LINE_W, line);
    strip(&mut p, m, g, (hl, -hw), (hl, hw), LINE_W, line);
    let (cl, cw) = CORNER;
    let (ia, ib) = (hl - e - cw / 2.0, hw - e - cw / 2.0);
    for (sa, sb) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        strip(&mut p, m, g, (sa * (ia + cw / 2.0), sb * ib), (sa * (ia + cw / 2.0 - cl), sb * ib), cw, colour);
        strip(&mut p, m, g, (sa * ia, sb * (ib + cw / 2.0)), (sa * ia, sb * (ib + cw / 2.0 - cl)), cw, colour);
    }
    strip(&mut p, m, g, (-hl + e + ENTRY_BAR / 2.0, -hw + e + cw), (-hl + e + ENTRY_BAR / 2.0, hw - e - cw), ENTRY_BAR, colour);
    let (fa, fb) = (-hl, hw + StallMark::SIGN_OUT);
    let top = StallMark::SIGN_LOW + StallMark::SIGN_H;
    let grey = lin(POST);
    let fwd = [m.fwd[0] as f32, 0.0, -(m.fwd[1] as f32)];
    let side = [m.side[0] as f32, 0.0, -(m.side[1] as f32)];
    let base = ground_pt(m, g, fa, fb, 0.0);
    let at = |da: f64, db: f64, h: f64| { let w = m.at(fa + da, fb + db); [w.0 as f32, base[1] + h as f32, -(w.1 as f32)] };
    let r = POST_HALF;
    for (da, db, n) in [(-r, 0.0, [-fwd[0], 0.0, -fwd[2]]), (r, 0.0, fwd), (0.0, -r, [-side[0], 0.0, -side[2]]), (0.0, r, side)] {
        let (sa, sb) = if da != 0.0 { (0.0, r) } else { (r, 0.0) };
        quad(&mut p, [at(da - sa, db - sb, 0.0), at(da + sa, db + sb, 0.0), at(da + sa, db + sb, top), at(da - sa, db - sb, top)], [[0.0; 2]; 4], n, grey);
    }
    let (bw, lo, hi) = (StallMark::SIGN_W / 2.0, StallMark::SIGN_LOW, top);
    let rgt = right(m);
    let bc = board_centre(m, 0.06);
    let bk = |u: f64, h: f64| { let w = (bc.0 + u * rgt.0, bc.1 + u * rgt.1); [w.0 as f32, base[1] + h as f32, -(w.1 as f32)] };
    quad(&mut p, [bk(-bw, lo), bk(bw, lo), bk(bw, hi), bk(-bw, hi)], [[0.0; 2]; 4], fwd, grey);
    p
}

fn board_centre(m: &StallMark, da: f64) -> (f64, f64) { let (x, z) = m.sign_board(); (x + da * m.fwd[0], z + da * m.fwd[1]) }

pub fn right(m: &StallMark) -> (f64, f64) { (m.fwd[1], -m.fwd[0]) }

pub fn name_picture(f: &Font, name: &str, rgb: Rgb, w: usize, h: usize) -> Canvas {
    let mut c = Canvas::new(w, h);
    c.quad(0.0, 0.0, w as f32, h as f32, rgb);
    let ink = ink_on(rgb);
    let t = name.to_uppercase();
    let sc = ((w as f32 - 24.0) / f.width(&t).max(1.0)).min((h as f32 - 16.0) / f.lineh.max(1.0));
    c.text(f, (w as f32 - f.width(&t) * sc) / 2.0, (h as f32 - f.lineh * sc) / 2.0, &t, ink, sc);
    c
}

pub fn ink_on(rgb: Rgb) -> Rgb { if 0.299 * rgb.0 + 0.587 * rgb.1 + 0.114 * rgb.2 > 0.55 { (0.02, 0.02, 0.02) } else { (0.97, 0.97, 0.97) } }

pub fn board_picture(f: &Font, name: &str, rgb: Rgb, w: usize, h: usize) -> Canvas {
    let mut c = Canvas::new(w, h);
    let (wf, hf) = (w as f32, h as f32);
    let b = (0.035 * hf).max(3.0);
    c.quad(0.0, 0.0, wf, hf, (0.03, 0.03, 0.03));
    let split = 0.60 * hf;
    c.quad(b, b, wf - 2.0 * b, split - 1.5 * b, (0.98, 0.84, 0.10));
    let t = "PIT IN";
    let sc = ((wf - 4.0 * b) / f.width(t)).min((split - 3.0 * b) / f.lineh);
    c.text(f, (wf - f.width(t) * sc) / 2.0, b + (split - 1.5 * b - f.lineh * sc) / 2.0, t, (0.02, 0.02, 0.02), sc);
    c.quad(b, split + 0.5 * b, wf - 2.0 * b, hf - split - 1.5 * b, rgb);
    let n = name.to_uppercase();
    let sn = ((wf - 4.0 * b) / f.width(&n).max(1.0)).min((hf - split - 3.0 * b) / f.lineh);
    c.text(f, (wf - f.width(&n) * sn) / 2.0, split + 0.5 * b + (hf - split - 1.5 * b - f.lineh * sn) / 2.0, &n, ink_on(rgb), sn);
    c
}

pub fn pieces(m: &StallMark, name: &str, rgb: Rgb, f: &Font, g: Option<&dyn Ground>) -> Vec<Piece> {
    let mut out = vec![Piece { part: paint(m, rgb, g), tex: None }];
    let (hl, hw) = (m.len / 2.0, m.wid / 2.0);
    let rgt = right(m);
    let (a0, a1) = (-hl + LINE_W + ENTRY_BAR + 0.25, -hl + LINE_W + ENTRY_BAR + 0.25 + 1.8_f64.min(m.len - 1.2));
    let half = hw - LINE_W - CORNER.1 - 0.05;
    let rb = |u: f64| -> f64 { let (sx, sz) = (m.side[0], m.side[1]); u * (rgt.0 * sx + rgt.1 * sz) };
    let mut p = Part::default();
    let v = [ground_pt(m, g, a0, rb(-half), LIFT + 0.005), ground_pt(m, g, a0, rb(half), LIFT + 0.005), ground_pt(m, g, a1, rb(half), LIFT + 0.005), ground_pt(m, g, a1, rb(-half), LIFT + 0.005)];
    quad(&mut p, v, [[0.01, 0.99], [0.99, 0.99], [0.99, 0.01], [0.01, 0.01]], [0.0, 1.0, 0.0], [1.0; 3]);
    let c = name_picture(f, name, rgb, 512, 192);
    out.push(Piece { part: p, tex: Some((c.w as u32, c.h as u32, c.rgba8())) });
    let (fa, fb) = (-hl, hw + StallMark::SIGN_OUT);
    let base = ground_pt(m, g, fa, fb, 0.0);
    let (bw, lo, hi) = (StallMark::SIGN_W / 2.0, StallMark::SIGN_LOW, StallMark::SIGN_LOW + StallMark::SIGN_H);
    let fc = board_centre(m, -0.06);
    let at = |u: f64, h: f64| [(fc.0 + u * rgt.0) as f32, base[1] + h as f32, -((fc.1 + u * rgt.1) as f32)];
    let mut p = Part::default();
    let back = [-(m.fwd[0] as f32), 0.0, m.fwd[1] as f32];
    quad(&mut p, [at(-bw, lo), at(bw, lo), at(bw, hi), at(-bw, hi)], [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]], back, [1.0; 3]);
    let c = board_picture(f, name, rgb, 384, 256);
    out.push(Piece { part: p, tex: Some((c.w as u32, c.h as u32, c.rgba8())) });
    out
}

