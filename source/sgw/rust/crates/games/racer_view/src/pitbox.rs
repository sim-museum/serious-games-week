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

#[cfg(test)]
mod tests {
    use super::*;
    fn mark(mine: bool) -> StallMark {
        StallMark { id: 2, mine, c: [100.0, 5.0, 200.0], fwd: [1.0, 0.0], side: [0.0, -1.0], len: 4.95, wid: 2.5, name: "Ann".into(), colour: String::new() }
    }
    fn nrm(p: &Part, i: usize) -> [f32; 3] {
        let (a, b, c) = (p.pos[3 * i], p.pos[3 * i + 1], p.pos[3 * i + 2]);
        let (u, w) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]]
    }

    #[test]
    fn the_paint_lies_in_and_round_the_stall_and_faces_up() {
        let m = mark(true);
        let p = paint(&m, (0.9, 0.1, 0.1), None);
        assert_eq!(p.pos.len() % 3, 0);
        let painted: Vec<&[f32; 3]> = p.pos.iter().filter(|v| (v[1] - (5.0 + LIFT as f32)).abs() < 1e-4).collect();
        assert!(painted.len() > 100);
        for v in &painted {
            let (a, b) = (v[0] as f64 - 100.0, -(v[2] as f64) - 200.0);
            assert!(a.abs() <= m.len / 2.0 + LINE_W + 1e-3 && (-b).abs() <= m.wid / 2.0 + LINE_W / 2.0 + 1e-3, "paint at ({a:.2}, {b:.2})");
        }
        for i in 0..p.pos.len() / 3 { if p.pos[3 * i][1] == p.pos[3 * i + 1][1] && p.pos[3 * i][1] == p.pos[3 * i + 2][1] && (p.pos[3 * i][1] - (5.0 + LIFT as f32)).abs() < 1e-4 { assert!(nrm(&p, i)[1] > 0.0, "paint faces up"); } }
        assert!(p.col.contains(&lin(YELLOW)) && !p.col.contains(&lin(WHITE)) && p.col.contains(&lin((0.9, 0.1, 0.1))));
        assert!(paint(&mark(false), (0.9, 0.1, 0.1), None).col.contains(&lin(WHITE)));
        let top = p.pos.iter().map(|v| v[1]).fold(0.0, f32::max);
        assert!((top - (5.0 + (StallMark::SIGN_LOW + StallMark::SIGN_H) as f32)).abs() < 1e-4);
        let posts: Vec<&[f32; 3]> = p.pos.iter().filter(|v| v[1] > 5.5).collect();
        let (sx, sz) = m.sign_foot();
        let (cx, cz) = m.sign_board();
        assert!(posts.iter().all(|v| (v[0] as f64 - sx).abs() < 0.1 && (((-(v[2] as f64)) - sz).abs() < 0.06 || ((-(v[2] as f64)) - cz).abs() <= StallMark::SIGN_W / 2.0 + 1e-3)));
        assert!((cx - sx).abs() < 1e-9 && (cz - sz).abs() > 0.5, "the board hangs in from its post");
        assert!(sx < 100.0 - m.len / 2.0 + 0.01 && sz < 200.0 - m.wid / 2.0, "entry end, garage side: ({sx}, {sz})");
    }

    #[test]
    fn the_board_faces_the_approaching_driver_and_the_name_reads_from_the_seat() {
        let m = mark(false);
        let f = Font::load32();
        let ps = pieces(&m, "Ann", (0.2, 0.4, 0.9), &f, None);
        assert_eq!(ps.len(), 3);
        let b = &ps[2].part;
        let n = nrm(b, 0); assert!(n[0] < 0.0 && n[1].abs() < 1e-6, "{n:?}");
        let ys: Vec<f32> = b.pos.iter().map(|v| v[1]).collect();
        assert!((ys.iter().cloned().fold(f32::MAX, f32::min) - (5.0 + StallMark::SIGN_LOW as f32)).abs() < 1e-4);
        let left = b.pos.iter().zip(&b.uv).find(|(_, uv)| uv[0] == 0.0).unwrap().0;
        let rgt = b.pos.iter().zip(&b.uv).find(|(_, uv)| uv[0] == 1.0).unwrap().0;
        assert!(left[2] < rgt[2], "left {left:?} right {rgt:?}");
        let g = &ps[1].part;
        assert!(nrm(g, 0)[1] > 0.0);
        let far = g.pos.iter().zip(&g.uv).filter(|(_, uv)| uv[1] < 0.5).map(|(p, _)| p[0]).fold(f32::MIN, f32::max);
        let near = g.pos.iter().zip(&g.uv).filter(|(_, uv)| uv[1] > 0.5).map(|(p, _)| p[0]).fold(f32::MAX, f32::min);
        assert!(far > near);
        let gl = g.pos.iter().zip(&g.uv).find(|(_, uv)| uv[0] < 0.5).unwrap().0; let gr = g.pos.iter().zip(&g.uv).find(|(_, uv)| uv[0] > 0.5).unwrap().0;
        assert!(gl[2] < gr[2]);
        let (w, h, px) = ps[2].tex.as_ref().unwrap();
        let at = |x: u32, y: u32| { let i = 4 * (y * w + x) as usize; [px[i], px[i + 1], px[i + 2]] };
        assert!(at(12, 40)[0] > 200 && at(12, 40)[2] < 80, "yellow panel");
        assert_eq!(at(14, h - 14), [51, 102, 230], "the driver's colour");
        let (w2, h2, px2) = ps[1].tex.as_ref().unwrap();
        let inked = px2.chunks(4).filter(|q| q[0] > 200 && q[1] > 200).count();
        assert!(inked > 200 && (*w2, *h2) == (512, 192), "white ink on the dark blue: {inked}");
    }

    #[test]
    fn names_and_colours_for_each_stall() {
        let mut m = mark(true); m.name.clear();
        assert_eq!(who(&m, "Bo", Some((1.0, 0.0, 0.0))), ("Bo".to_string(), (1.0, 0.0, 0.0)));
        assert_eq!(who(&m, "", None).0, "YOUR BOX");
        let mut o = mark(false); o.name.clear();
        assert_eq!(who(&o, "Bo", Some((1.0, 0.0, 0.0))), ("Driver 2".to_string(), NO_COLOUR), "another's stall never takes your name or colour");
        assert_eq!(ink_on((1.0, 1.0, 0.2)), (0.02, 0.02, 0.02));
        assert_eq!(ink_on((0.1, 0.1, 0.5)), (0.97, 0.97, 0.97));
    }
}
