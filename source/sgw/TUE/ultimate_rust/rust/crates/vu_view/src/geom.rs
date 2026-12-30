// SPDX-License-Identifier: MPL-2.0

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

#[derive(Clone, Default)]
pub struct Shape {
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    pub shade: Vec<f32>,
    pub idx: Vec<u32>,
}

pub fn rot(axis: Vec3, angle: f32) -> Mat3 {
    Mat3::from_quat(Quat::from_axis_angle(axis.normalize(), angle))
}

pub fn scaled(b: Mat3, s: Vec3) -> Mat3 {
    Mat3::from_diagonal(s) * b
}

pub fn lightened(c: Color, a: f32) -> Color {
    let s = c.to_srgba();
    let f = |v: f32| if a >= 0.0 { v + (1.0 - v) * a } else { v * (1.0 + a) };
    Color::srgba(f(s.red), f(s.green), f(s.blue), s.alpha)
}
pub fn darkened(c: Color, a: f32) -> Color {
    let s = c.to_srgba();
    Color::srgba(s.red * (1.0 - a), s.green * (1.0 - a), s.blue * (1.0 - a), s.alpha)
}
pub fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let (a, b) = (a.to_srgba(), b.to_srgba());
    Color::srgb(a.red + (b.red - a.red) * t, a.green + (b.green - a.green) * t, a.blue + (b.blue - a.blue) * t)
}
pub fn scale_color(c: Color, k: f32) -> Color {
    let s = c.to_srgba();
    Color::srgb((s.red * k).min(1.0), (s.green * k).min(1.0), (s.blue * k).min(1.0))
}

impl Shape {
    pub fn quad() -> Shape {
        Shape {
            pos: vec![[-0.5, -0.5, 0.0], [0.5, -0.5, 0.0], [0.5, 0.5, 0.0], [-0.5, 0.5, 0.0]],
            nrm: vec![[0.0, 0.0, 1.0]; 4],
            uv: vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            shade: vec![1.0; 4],
            idx: vec![0, 1, 2, 0, 2, 3],
        }
    }

    pub fn cuboid() -> Shape {
        let mut s = Shape::default();
        let faces: [(Vec3, Vec3, Vec3); 6] = [
            (Vec3::X, Vec3::Y, Vec3::Z),
            (Vec3::NEG_X, Vec3::Y, Vec3::NEG_Z),
            (Vec3::Y, Vec3::Z, Vec3::X),
            (Vec3::NEG_Y, Vec3::Z, Vec3::NEG_X),
            (Vec3::Z, Vec3::Y, Vec3::NEG_X),
            (Vec3::NEG_Z, Vec3::Y, Vec3::X),
        ];
        for (n, up, right) in faces {
            let b = s.pos.len() as u32;
            for (u, v) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let p = n * 0.5 + right * (u * 0.5) + up * (v * 0.5);
                s.pos.push(p.to_array());
                s.nrm.push(n.to_array());
                s.uv.push([(u + 1.0) * 0.5, 1.0 - (v + 1.0) * 0.5]);
                s.shade.push(1.0);
            }
            s.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        }
        for t in s.idx.chunks_mut(3) {
            let (a, b, c) = (Vec3::from(s.pos[t[0] as usize]), Vec3::from(s.pos[t[1] as usize]), Vec3::from(s.pos[t[2] as usize]));
            let n = Vec3::from(s.nrm[t[0] as usize]);
            if (b - a).cross(c - a).dot(n) < 0.0 {
                t.swap(1, 2);
            }
        }
        s
    }

    pub fn cylinder(top: f32, bottom: f32, h: f32, seg: u32, caps: bool) -> Shape {
        let mut s = Shape::default();
        let slope = (bottom - top) / h;
        for i in 0..=seg {
            let a = std::f32::consts::TAU * i as f32 / seg as f32;
            let (c, sn) = (a.cos(), a.sin());
            let n = Vec3::new(c, slope, sn).normalize();
            for (r, y, v) in [(top, h * 0.5, 0.0), (bottom, -h * 0.5, 1.0)] {
                s.pos.push([c * r, y, sn * r]);
                s.nrm.push(n.to_array());
                s.uv.push([i as f32 / seg as f32, v]);
                s.shade.push(1.0);
            }
        }
        for i in 0..seg {
            let b = i * 2;
            s.idx.extend([b, b + 2, b + 1, b + 1, b + 2, b + 3]);
        }
        if caps {
            for (r, y, up) in [(top, h * 0.5, 1.0f32), (bottom, -h * 0.5, -1.0)] {
                let c0 = s.pos.len() as u32;
                s.pos.push([0.0, y, 0.0]);
                s.nrm.push([0.0, up, 0.0]);
                s.uv.push([0.5, 0.5]);
                s.shade.push(1.0);
                for i in 0..=seg {
                    let a = std::f32::consts::TAU * i as f32 / seg as f32;
                    s.pos.push([a.cos() * r, y, a.sin() * r]);
                    s.nrm.push([0.0, up, 0.0]);
                    s.uv.push([0.5 + a.cos() * 0.5, 0.5 + a.sin() * 0.5]);
                    s.shade.push(1.0);
                }
                for i in 0..seg {
                    if up > 0.0 {
                        s.idx.extend([c0, c0 + 2 + i, c0 + 1 + i]);
                    } else {
                        s.idx.extend([c0, c0 + 1 + i, c0 + 2 + i]);
                    }
                }
            }
        }
        s
    }

    pub fn bumpy_sphere(segs: u32, rings: u32, bump: impl Fn(Vec3) -> f32) -> Shape {
        let mut s = Shape::default();
        for r in 0..=rings {
            let th = std::f32::consts::PI * r as f32 / rings as f32;
            for i in 0..=segs {
                let ph = std::f32::consts::TAU * i as f32 / segs as f32;
                let v = Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin());
                s.pos.push((v * bump(v)).to_array());
                s.uv.push([i as f32 / segs as f32, r as f32 / rings as f32]);
                s.shade.push((0.55 + 0.45 * (v.y * 0.5 + 0.5)).clamp(0.0, 1.0));
            }
        }
        for r in 0..rings {
            for i in 0..segs {
                let a = r * (segs + 1) + i;
                let b = a + segs + 1;
                if r != 0 {
                    s.idx.extend([a, a + 1, b]);
                }
                if r != rings - 1 {
                    s.idx.extend([a + 1, b + 1, b]);
                }
            }
        }
        s.nrm = vec![[0.0; 3]; s.pos.len()];
        for t in s.idx.chunks(3) {
            let (a, b, c) = (Vec3::from(s.pos[t[0] as usize]), Vec3::from(s.pos[t[1] as usize]), Vec3::from(s.pos[t[2] as usize]));
            let n = (b - a).cross(c - a);
            for &k in t {
                let q = Vec3::from(s.nrm[k as usize]) + n;
                s.nrm[k as usize] = q.to_array();
            }
        }
        for n in s.nrm.iter_mut() {
            *n = Vec3::from(*n).normalize_or_zero().to_array();
        }
        s
    }

    pub fn capsule(radius: f32, height: f32, segs: u32, rings: u32) -> Shape {
        let half = (height - 2.0 * radius) * 0.5;
        let mut s = Shape::bumpy_sphere(segs, rings * 2, |_| 1.0);
        for p in s.pos.iter_mut() {
            let y = p[1];
            p[0] *= radius;
            p[2] *= radius;
            p[1] = y * radius + if y >= 0.0 { half } else { -half };
        }
        s
    }

    pub fn ellipsoid(rx: f32, ry: f32, segs: u32, rings: u32) -> Shape {
        let mut s = Shape::bumpy_sphere(segs, rings, |_| 1.0);
        for (p, n) in s.pos.iter_mut().zip(s.nrm.iter_mut()) {
            p[0] *= rx;
            p[2] *= rx;
            p[1] *= ry;
            let nn = Vec3::new(n[0] / rx, n[1] / ry, n[2] / rx).normalize_or_zero();
            *n = nn.to_array();
        }
        s
    }

    pub fn prism(size: Vec3) -> Shape {
        let (w, h, d) = (size.x * 0.5, size.y * 0.5, size.z * 0.5);
        let a = [-w, -h, -d];
        let b = [w, -h, -d];
        let c = [0.0, h, -d];
        let a2 = [-w, -h, d];
        let b2 = [w, -h, d];
        let c2 = [0.0, h, d];
        let mut s = Shape::default();
        let mut tri = |p: [[f32; 3]; 3]| {
            let n = (Vec3::from(p[1]) - Vec3::from(p[0])).cross(Vec3::from(p[2]) - Vec3::from(p[0])).normalize_or_zero();
            let b0 = s.pos.len() as u32;
            for q in p {
                s.pos.push(q);
                s.nrm.push(n.to_array());
                s.uv.push([0.0, 0.0]);
                s.shade.push(1.0);
            }
            s.idx.extend([b0, b0 + 1, b0 + 2]);
        };
        tri([a2, b2, c2]);
        tri([b, a, c]);
        let mut quad = |p: [f32; 3], q: [f32; 3], r: [f32; 3], t: [f32; 3]| {
            let n = (Vec3::from(q) - Vec3::from(p)).cross(Vec3::from(r) - Vec3::from(p)).normalize_or_zero();
            let b0 = s.pos.len() as u32;
            for v in [p, q, r, t] {
                s.pos.push(v);
                s.nrm.push(n.to_array());
                s.uv.push([0.0, 0.0]);
                s.shade.push(1.0);
            }
            s.idx.extend([b0, b0 + 1, b0 + 2, b0, b0 + 2, b0 + 3]);
        };
        quad(a, a2, c2, c);
        quad(b2, b, c, c2);
        quad(b, b2, a2, a);
        s
    }
}

#[derive(Default)]
pub struct Builder {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u32>,
}

impl Builder {
    pub fn is_empty(&self) -> bool {
        self.idx.is_empty()
    }
    pub fn add(&mut self, s: &Shape, m: Mat3, origin: Vec3, color: Color) {
        let base = self.pos.len() as u32;
        let nm = m.inverse().transpose();
        let c = color.to_linear();
        for i in 0..s.pos.len() {
            self.pos.push((m * Vec3::from(s.pos[i]) + origin).to_array());
            self.nrm.push((nm * Vec3::from(s.nrm[i])).normalize_or_zero().to_array());
            self.uv.push(s.uv[i]);
            let k = s.shade[i];
            let sc = scale_color(color, k).to_linear();
            let _ = c;
            self.col.push([sc.red, sc.green, sc.blue, sc.alpha]);
        }
        let flip = m.determinant() < 0.0;
        for t in s.idx.chunks(3) {
            if flip {
                self.idx.extend([base + t[0], base + t[2], base + t[1]]);
            } else {
                self.idx.extend([base + t[0], base + t[1], base + t[2]]);
            }
        }
    }
    pub fn tri(&mut self, p: [Vec3; 3], cols: [Color; 3], n: Option<Vec3>) {
        let n = n.unwrap_or_else(|| (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero());
        let base = self.pos.len() as u32;
        for k in 0..3 {
            self.pos.push(p[k].to_array());
            self.nrm.push(n.to_array());
            self.uv.push([0.0, 0.0]);
            let l = cols[k].to_linear();
            self.col.push([l.red, l.green, l.blue, l.alpha]);
        }
        self.idx.extend([base, base + 1, base + 2]);
    }
    pub fn build(self) -> Mesh {
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.pos);
        m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.nrm);
        m.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uv);
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.col);
        m.insert_indices(Indices::U32(self.idx));
        m
    }
}

pub fn mat(c: Color, rough: f32) -> StandardMaterial {
    StandardMaterial { base_color: c, perceptual_roughness: rough, ..default() }
}
pub fn unlit(c: Color) -> StandardMaterial {
    StandardMaterial { base_color: c, unlit: true, ..default() }
}
pub fn vcol(rough: f32) -> StandardMaterial {
    StandardMaterial { base_color: Color::WHITE, perceptual_roughness: rough, ..default() }
}
