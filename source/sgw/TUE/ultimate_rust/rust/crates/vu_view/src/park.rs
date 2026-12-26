// SPDX-License-Identifier: MPL-2.0

use crate::geom::*;
use crate::noise::Noise;
use crate::world::SceneCfg;
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::f32::consts::{PI, TAU};
use vu_gd::GdRng;
use vu_sim::field::{HALF_L, HALF_W};

const HL: f32 = HALF_L as f32;
const HW: f32 = HALF_W as f32;
const SHORE: f32 = -(HW + 44.0);
const WEST_SHORE: f32 = -(HL + 70.0);
const SAND: f32 = 20.0;
const PATH_W: f32 = 3.2;
const PATH_X: (f32, f32) = (WEST_SHORE + SAND, 450.0);

const LIGHT_SECTORS: usize = 12;
const LIGHT_R: f32 = 14.0;
const SUN_FROM: f32 = -40.0;
const PRUNE: [f32; 2] = [1.8, 3.4];
const SHADE_RISE: f32 = 0.15;
const LOW_BAND: f32 = 0.4;
const EDGE_DENSE: f32 = 0.4;
const EDGE_MORE: f32 = 2.0;
const REACH_LIGHT: f32 = 0.6;
const LOW_TIP: f32 = 0.3;

struct Rg(GdRng);
impl Rg {
    fn f(&mut self, a: f32, b: f32) -> f32 {
        self.0.randf_range(a as f64, b as f64) as f32
    }
    fn u(&mut self) -> f32 {
        self.0.randf() as f32
    }
    fn i(&mut self, a: i64, b: i64) -> i64 {
        self.0.randi_range(a, b)
    }
}

#[derive(Component)]
pub struct ParkRoot;

pub struct ParkPlugin;

impl Plugin for ParkPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(Update, update_trains);
    }
}

fn make_image(w: u32, h: u32, rgba: Vec<u8>, repeat: bool, srgb: bool) -> Image {
    let mut data = rgba.clone();
    let (mut cw, mut ch, mut cur) = (w as usize, h as usize, rgba);
    let mut levels = 1;
    while cw > 1 && ch > 1 {
        let (nw, nh) = (cw / 2, ch / 2);
        let mut next = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                for c in 0..4 {
                    let s = |dx: usize, dy: usize| cur[((y * 2 + dy) * cw + x * 2 + dx) * 4 + c] as u32;
                    next[(y * nw + x) * 4 + c] = ((s(0, 0) + s(1, 0) + s(0, 1) + s(1, 1) + 2) / 4) as u8;
                }
            }
        }
        data.extend_from_slice(&next);
        cur = next;
        cw = nw;
        ch = nh;
        levels += 1;
    }
    let fmt = if srgb { TextureFormat::Rgba8UnormSrgb } else { TextureFormat::Rgba8Unorm };
    let mut img = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, data[..(w * h * 4) as usize].to_vec(), fmt, RenderAssetUsages::default());
    img.data = Some(data);
    img.texture_descriptor.mip_level_count = levels;
    let mode = if repeat { ImageAddressMode::Repeat } else { ImageAddressMode::ClampToEdge };
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: mode,
        mag_filter: bevy::image::ImageFilterMode::Linear,
        min_filter: bevy::image::ImageFilterMode::Linear,
        mipmap_filter: bevy::image::ImageFilterMode::Linear,
        ..default()
    });
    img
}

fn px(c: f32) -> u8 {
    (c.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn lawn_image() -> Image {
    let n = 512;
    let noise = Noise::new(1, 0.012, 5);
    let v = noise.tile(n, 6);
    let stops = [(0.0f32, [0.2f32, 0.36, 0.14]), (0.55, [0.25, 0.43, 0.17]), (1.0, [0.33, 0.5, 0.2])];
    let mut data = Vec::with_capacity(n * n * 4);
    for &t in &v {
        let (a, b) = if t < stops[1].0 { (stops[0], stops[1]) } else { (stops[1], stops[2]) };
        let k = ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        for c in 0..3 {
            data.push(px(a.1[c] + (b.1[c] - a.1[c]) * k));
        }
        data.push(255);
    }
    make_image(n as u32, n as u32, data, true, true)
}

fn dot(img: &mut [u8], w: i32, h: i32, x: i32, y: i32, rad: i32, c: [f32; 3]) {
    for dy in -rad..=rad {
        for dx in -rad..=rad {
            if dx * dx + dy * dy > rad * rad + rad {
                continue;
            }
            let (qx, qy) = (x + dx, y + dy);
            if qx >= 0 && qy >= 0 && qx < w && qy < h {
                let o = ((qy * w + qx) * 4) as usize;
                img[o] = px(c[0]);
                img[o + 1] = px(c[1]);
                img[o + 2] = px(c[2]);
                img[o + 3] = 255;
            }
        }
    }
}

fn spray_image() -> Image {
    let (w, h) = (256i32, 128i32);
    let mut img = vec![0u8; (w * h * 4) as usize];
    let mut r = Rg(GdRng::with_seed(77));
    let mid = h as f32 * 0.5;
    for x in 4..w - 4 {
        dot(&mut img, w, h, x, mid as i32, 1, [0.55, 0.5, 0.45]);
    }
    let mut x0 = 6.0f32;
    while x0 < (w - 10) as f32 {
        let side = if r.u() < 0.5 { -1.0f32 } else { 1.0 };
        let reach = (1.0 - x0 / w as f32) * mid * r.f(0.55, 0.95) + 6.0;
        let ang = r.f(0.5, 0.9);
        for s in 0..reach as i32 {
            let px_ = x0 + ang.cos() * s as f32;
            let py = mid + side * ang.sin() * s as f32;
            let shade = r.f(0.7, 1.0);
            dot(&mut img, w, h, px_ as i32, py as i32, 1, [shade; 3]);
            if s % 2 == 0 {
                for side2 in [-1.0f32, 1.0] {
                    for q in 0..7 {
                        let nx = px_ + q as f32 * 0.8;
                        let ny = py + side2 * q as f32 * 0.9;
                        dot(&mut img, w, h, nx as i32, ny as i32, 0, [shade * 0.9, shade * 0.95, shade * 0.9]);
                    }
                }
            }
        }
        x0 += r.f(2.5, 4.5);
    }
    make_image(w as u32, h as u32, img, false, true)
}

fn leaf_image() -> Image {
    let sz = 128i32;
    let mut img = vec![0u8; (sz * sz * 4) as usize];
    let mut r = Rg(GdRng::with_seed(91));
    for _ in 0..60 {
        let a = r.u() * TAU;
        let d = r.u().powf(0.7) * sz as f32 * 0.36;
        let cx = sz as f32 * 0.5 + a.cos() * d;
        let cy = sz as f32 * 0.5 + a.sin() * d;
        let ang = r.u() * TAU;
        let ln = r.f(9.0, 15.0);
        let wd = ln * r.f(0.45, 0.6);
        let shade = r.f(0.65, 1.0);
        let ax = Vec2::new(ang.cos(), ang.sin());
        let ay = Vec2::new(-ax.y, ax.x);
        for py in (cy - ln) as i32..=(cy + ln) as i32 {
            for pxl in (cx - ln) as i32..=(cx + ln) as i32 {
                if pxl < 0 || py < 0 || pxl >= sz || py >= sz {
                    continue;
                }
                let q = Vec2::new(pxl as f32 - cx, py as f32 - cy);
                let u = q.dot(ax) / ln;
                let v = q.dot(ay) / wd;
                let half = (1.0 - u * u) * (1.0 - 0.35 * u);
                if u.abs() <= 1.0 && v.abs() <= half {
                    let vein = if v.abs() < 0.06 { 0.88 } else { 1.0 };
                    let o = ((py * sz + pxl) * 4) as usize;
                    let c = px(shade * vein);
                    img[o] = c;
                    img[o + 1] = c;
                    img[o + 2] = c;
                    img[o + 3] = 255;
                }
            }
        }
    }
    make_image(sz as u32, sz as u32, img, false, true)
}

fn city_image() -> Image {
    let (w, h) = (16usize, 64usize);
    let mut data = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let floor_line = y % 4 == 0;
            let win = (x % 4 != 0) && !floor_line;
            let c = if win { [0.75f32, 0.8, 0.82] } else { [1.0, 1.0, 1.0] };
            let o = (y * w + x) * 4;
            data[o] = px(c[0]);
            data[o + 1] = px(c[1]);
            data[o + 2] = px(c[2]);
            data[o + 3] = 255;
        }
    }
    make_image(w as u32, h as u32, data, true, true)
}

fn tree_light(plan: &[(Vec3, f32, bool)], i: usize) -> Vec<f32> {
    let me = plan[i].0;
    let h = plan[i].1;
    let mut shut = vec![0.0f32; LIGHT_SECTORS];
    for (j, q) in plan.iter().enumerate() {
        if j == i {
            continue;
        }
        let off = q.0 - me;
        let d = Vec2::new(off.x, off.z).length();
        if d >= LIGHT_R || d < 0.01 {
            continue;
        }
        let block = (1.0 - d / LIGHT_R) * (q.1 / h * 1.5).clamp(0.0, 1.0);
        let ang = off.z.atan2(off.x);
        let half = 4.0f32.atan2(d);
        for s in 0..LIGHT_SECTORS {
            let a = TAU * s as f32 / LIGHT_SECTORS as f32;
            let mut dd = (a - ang + PI).rem_euclid(TAU) - PI;
            dd = dd.abs();
            if dd <= half + PI / LIGHT_SECTORS as f32 {
                shut[s] = (shut[s] + block).min(1.0);
            }
        }
    }
    let sun = SUN_FROM.to_radians();
    let sun_way = Vec2::new(-sun.sin(), -sun.cos());
    (0..LIGHT_SECTORS)
        .map(|s| {
            let a = TAU * s as f32 / LIGHT_SECTORS as f32;
            let sunny = Vec2::new(a.cos(), a.sin()).dot(sun_way).max(0.0);
            (1.0 - shut[s]) * (0.8 + 0.2 * sunny)
        })
        .collect()
}
fn light_way(light: &[f32], yaw: f32) -> f32 {
    let k = (yaw / TAU * LIGHT_SECTORS as f32).round() as i32;
    light[k.rem_euclid(LIGHT_SECTORS as i32) as usize]
}
fn light_mean(light: &[f32]) -> f32 {
    light.iter().sum::<f32>() / light.len() as f32
}

struct Trees {
    spray: Vec<(Mat3, Vec3, Color)>,
    leaf: Vec<(Mat3, Vec3, Color)>,
    clumps: Vec<(Mat3, Vec3, Color)>,
    trunks: Vec<(Mat3, Vec3, Color)>,
}

#[derive(Clone, Copy)]
struct Species {
    dark: Color,
    light: Color,
    reach: f32,
    droop: f32,
}

const SPECIES: [Species; 3] = [
    Species { dark: Color::srgb(0.07, 0.16, 0.1), light: Color::srgb(0.12, 0.23, 0.14), reach: 1.0, droop: 0.0 },
    Species { dark: Color::srgb(0.10, 0.20, 0.10), light: Color::srgb(0.17, 0.29, 0.13), reach: 1.3, droop: 0.15 },
    Species { dark: Color::srgb(0.09, 0.19, 0.13), light: Color::srgb(0.15, 0.27, 0.18), reach: 0.85, droop: 0.08 },
];

fn conifer(rng: &mut Rg, tr: &mut Trees, base: Vec3, h: f32, light: &[f32]) {
    conifer_of(rng, tr, base, h, light, &SPECIES[0], 1.0);
}

fn conifer_of(rng: &mut Rg, tr: &mut Trees, base: Vec3, h: f32, light: &[f32], sp: &Species, lod: f32) {
    let open = light_mean(light);
    let crown = rng.f(PRUNE[0], PRUNE[1]) + (1.0 - open).powf(1.3) * h * rng.f(0.0, SHADE_RISE);
    let reach = h * rng.f(0.15, 0.21) * sp.reach;
    let green = lerp_color(sp.dark, sp.light, rng.u());
    let lean = Vec3::new(rng.f(-0.02, 0.02), 1.0, rng.f(-0.02, 0.02)).normalize();
    let axis = if lean != Vec3::Y { Vec3::Y.cross(lean).normalize() } else { Vec3::X };
    tr.trunks.push((scaled(rot(axis, Vec3::Y.angle_between(lean)), Vec3::new(h * 0.011, h, h * 0.011)), base + lean * h * 0.5, Color::srgb(0.24, 0.17, 0.13)));
    let mut y = crown;
    while y < h * 0.985 {
        let t = (y - crown) / (h - crown);
        let low = t < LOW_BAND;
        let whorl = ((rng.i(4, 6) + if low { (open * EDGE_MORE).round() as i64 } else { 0 }) as f32 * (0.55 + 0.45 * lod)).round().max(3.0) as i64;
        let turn = rng.u() * TAU;
        for j in 0..whorl {
            if rng.u() < 0.1 {
                continue;
            }
            let yaw = turn + TAU * j as f32 / whorl as f32 + rng.f(-0.35, 0.35);
            let lit = light_way(light, yaw);
            if low && rng.u() > 0.25 + 0.75 * lit {
                continue;
            }
            let mut r = reach * (1.0 - t).powf(0.8) * rng.f(0.6, 1.15) + 0.35;
            if low {
                r *= 1.0 - REACH_LIGHT * 0.5 + REACH_LIGHT * lit;
            }
            let mut droop = 0.75 + (0.15 - 0.75) * t + rng.f(-0.15, 0.15) + sp.droop;
            if low {
                droop += (0.25 - droop) * lit;
            }
            r = r.min(0.5f32.max((y - LOW_TIP) / (0.5 * droop.sin() + 0.3))) * (1.0 + 0.5 * (1.0 - lod));
            let out = Vec3::new(yaw.cos(), 0.0, yaw.sin());
            let b = rot(Vec3::Y, -yaw) * rot(Vec3::Z, -droop);
            let c = lightened(green, rng.f(-0.04, 0.1) + 0.12 * t);
            let at = base + lean * y + out * r * 0.42;
            for cross in 0..2 {
                let bb = b * rot(Vec3::X, cross as f32 * PI * 0.5 + rng.f(-0.25, 0.25));
                tr.spray.push((bb * Mat3::from_diagonal(Vec3::new(r, r * 0.7, 1.0)), at, c));
            }
        }
        y += rng.f(0.6, 1.0) * (1.0 + t * 0.4) * if low { 1.0 - EDGE_DENSE * open } else { 1.0 } / lod;
    }
}

fn natural_plan(rng: &mut Rg) -> Vec<(Vec3, f32, usize, f32)> {
    const SPACING: f32 = 3.4;
    let (x0, x1) = (HL + 24.0, HL + 120.0);
    let (z0, z1) = (SHORE + SAND + 8.0, HW + 45.0);
    let mut out: Vec<(Vec3, f32, usize, f32)> = vec![];
    let free = |out: &Vec<(Vec3, f32, usize, f32)>, x: f32, z: f32| out.iter().all(|t| Vec2::new(t.0.x - x, t.0.z - z).length() >= SPACING);
    let mut put = |rng: &mut Rg, out: &mut Vec<(Vec3, f32, usize, f32)>, x: f32, z: f32, hk: f32, edge: bool| {
        if x < x0 - if edge { 14.0 } else { 0.0 } || x > x1 || z < z0 || z > z1 || !free(out, x, z) {
            return;
        }
        let sp = if edge { 1 + rng.i(0, 1) as usize } else { [0usize, 0, 0, 1, 2][rng.i(0, 4) as usize] };
        let (a, b) = match sp {
            0 => (28.0, 46.0),
            1 => (20.0, 34.0),
            _ => (18.0, 32.0),
        };
        let h = if edge { rng.f(9.0, 18.0) } else { rng.f(a, b) * hk };
        let far = if x > HL + 70.0 { 0.55 } else { 1.0 };
        out.push((Vec3::new(x, 0.0, z), h, sp, far));
    };
    for _ in 0..15 {
        let (cx, cz) = (rng.f(x0, x1), rng.f(z0, z1));
        let radius = rng.f(7.0, 16.0);
        let hk = rng.f(0.8, 1.1);
        for _ in 0..rng.i(7, 15) {
            let (a, d) = (rng.u() * TAU, radius * rng.u().sqrt());
            put(rng, &mut out, cx + a.cos() * d, cz + a.sin() * d, hk, false);
        }
    }
    for _ in 0..24 {
        let (x, z) = (rng.f(x0, x1), rng.f(z0, z1));
        let hk = rng.f(0.75, 1.0);
        put(rng, &mut out, x, z, hk, false);
    }
    for _ in 0..5 {
        let (cx, cz) = (rng.f(HL + 12.0, HL + 20.0), rng.f(-30.0, 40.0));
        for _ in 0..rng.i(2, 4) {
            let (a, d) = (rng.u() * TAU, 5.0 * rng.u().sqrt());
            put(rng, &mut out, cx + a.cos() * d, cz + a.sin() * d, 1.0, true);
        }
    }
    out
}

fn clump(rng: &mut Rg, tr: &mut Trees, at: Vec3, size: f32, tone: Color) {
    let axis = Vec3::new(rng.u(), rng.u(), rng.u()).normalize();
    let b = rot(axis, rng.u() * TAU);
    let s = Vec3::new(size * rng.f(0.85, 1.2), size * rng.f(0.7, 0.95), size * rng.f(0.85, 1.2));
    let b = scaled(b, s);
    let c = lightened(tone, rng.f(-0.08, 0.06));
    tr.clumps.push((b, at, c));
}

fn maple(rng: &mut Rg, tr: &mut Trees, base: Vec3, h: f32, light: &[f32]) {
    let open = light_mean(light);
    let fork = h * rng.f(0.2, 0.32) * (1.0 - 0.3 * open);
    tr.trunks.push((Mat3::from_diagonal(Vec3::new(0.32, fork, 0.32)), base + Vec3::new(0.0, fork * 0.5, 0.0), Color::srgb(0.26, 0.21, 0.17)));
    let tones = [Color::srgb(0.25, 0.4, 0.16), Color::srgb(0.3, 0.45, 0.18), Color::srgb(0.82, 0.62, 0.18), Color::srgb(0.78, 0.4, 0.14)];
    let tone = tones[rng.i(0, 3) as usize];
    let centre = base + Vec3::new(0.0, h * (0.62 - 0.08 * open), 0.0);
    let crx = h * rng.f(0.32, 0.42);
    let cry = h * rng.f(0.28, 0.34) * (1.0 + 0.25 * open);
    let mut ends = vec![];
    let limbs = rng.i(4, 6);
    for j in 0..limbs {
        let yaw = TAU * j as f32 / limbs as f32 + rng.f(-0.4, 0.4);
        let tip = centre + Vec3::new(yaw.cos() * crx * 0.7, rng.f(-0.1, 0.5) * cry, yaw.sin() * crx * 0.7);
        let root = base + Vec3::new(0.0, fork, 0.0);
        let dir = tip - root;
        let len = dir.length();
        let axis = Vec3::Y.cross(dir.normalize());
        let basis = if axis.length() > 0.001 { rot(axis.normalize(), Vec3::Y.angle_between(dir.normalize())) } else { Mat3::IDENTITY };
        tr.trunks.push((scaled(basis, Vec3::new(0.16, len, 0.16)), root + dir * 0.5, Color::srgb(0.27, 0.22, 0.18)));
        ends.push(tip);
    }
    for tip in &ends {
        for _ in 0..3 {
            let off = Vec3::new(rng.f(-1.0, 1.0), rng.f(-0.6, 1.0), rng.f(-1.0, 1.0)) * 1.2;
            let sz = rng.f(1.6, 2.6);
            clump(rng, tr, *tip + off, sz, tone);
        }
    }
    for _ in 0..14 {
        let mut d = Vec3::new(rng.f(-1.0, 1.0), rng.f(-0.6, 1.0), rng.f(-1.0, 1.0));
        if d.length() > 1.0 {
            d = d.normalize();
        }
        let sz = rng.f(1.8, 3.0);
        clump(rng, tr, centre + Vec3::new(d.x * crx, d.y * cry, d.z * crx) * 0.8, sz, tone);
    }
    for _ in 0..(open * 6.0).round() as i32 {
        let mut yaw = rng.u() * TAU;
        for _ in 0..3 {
            if rng.u() < light_way(light, yaw) {
                break;
            }
            yaw = rng.u() * TAU;
        }
        let mut low = centre + Vec3::new(yaw.cos() * crx * 0.85, -cry * rng.f(0.55, 0.8), yaw.sin() * crx * 0.85);
        low.y = low.y.max(base.y + 1.6);
        let sz = rng.f(1.4, 2.2);
        clump(rng, tr, low, sz, tone);
    }
    for _ in 0..340 {
        let d = Vec3::new(rng.f(-1.0, 1.0), rng.f(-0.7, 1.0), rng.f(-1.0, 1.0)).normalize();
        let p = centre + Vec3::new(d.x * crx, d.y * cry, d.z * crx) * rng.f(0.85, 1.08);
        let b = rot(Vec3::Y, rng.u() * TAU) * rot(Vec3::X, rng.f(-0.8, 0.8));
        let shade = 0.8 + 0.25 * d.y;
        let sc = rng.f(1.0, 1.7);
        let c = lightened(scale_color(tone, shade), rng.f(-0.06, 0.1));
        tr.leaf.push((b * Mat3::from_diagonal(Vec3::splat(sc)), p, c));
    }
}

struct Way {
    pts: Vec<Vec3>,
    length: f32,
}
impl Way {
    fn new(points: &[Vec3]) -> Way {
        let mut dense: Vec<Vec3> = vec![];
        for i in 0..points.len() - 1 {
            let h = |k: usize| (points[(k + 1).min(points.len() - 1)] - points[k.saturating_sub(1)]) * 0.22;
            let (p0, p3) = (points[i], points[i + 1]);
            let (p1, p2) = (p0 + h(i), p3 - h(i + 1));
            for s in 0..200 {
                let t = s as f32 / 200.0;
                let u = 1.0 - t;
                dense.push(p0 * u * u * u + p1 * 3.0 * u * u * t + p2 * 3.0 * u * t * t + p3 * t * t * t);
            }
        }
        dense.push(*points.last().unwrap());
        let mut cum = vec![0.0f32];
        for w in dense.windows(2) {
            cum.push(cum.last().unwrap() + w[0].distance(w[1]));
        }
        let length = *cum.last().unwrap();
        let n = length.floor() as usize;
        let mut pts = vec![];
        let mut j = 0;
        for k in 0..=n {
            let s = k as f32;
            while j + 1 < cum.len() - 1 && cum[j + 1] < s {
                j += 1;
            }
            let t = ((s - cum[j]) / (cum[j + 1] - cum[j]).max(1e-6)).clamp(0.0, 1.0);
            pts.push(dense[j].lerp(dense[j + 1], t));
        }
        pts.push(*dense.last().unwrap());
        Way { pts, length }
    }
    fn sample(&self, s: f32) -> Vec3 {
        let s = s.clamp(0.0, self.length);
        let k = s.floor() as usize;
        let k = k.min(self.pts.len() - 2);
        self.pts[k].lerp(self.pts[k + 1], s - k as f32)
    }
    fn frame(&self, s: f32) -> (Vec3, Vec3, Vec3, Vec3) {
        let at = self.sample(s.clamp(0.0, self.length));
        let ahead = self.sample((s + 1.0).clamp(0.0, self.length)) - self.sample((s - 1.0).clamp(0.0, self.length));
        let z = if ahead.length() > 0.01 { ahead.normalize() } else { Vec3::NEG_Z };
        let x = z.cross(Vec3::Y).normalize();
        let y = x.cross(z).normalize();
        (at, x, y, z)
    }
}

const GUIDE_Z: f32 = HW + 80.0;
const DECK_W: f32 = 8.4;
const DECK_D: f32 = 1.8;
const TRACK: f32 = 2.1;
const PIER_EVERY: f32 = 38.0;
const CAR_LEN: f32 = 17.0;
const CAR_GAP: f32 = 0.7;
const CARS: usize = 4;
const TRAIN_SPEED: f32 = 19.5;
const TRAIN_GAP: [f32; 2] = [60.0, 180.0];

struct Train {
    way: i32,
    cars: Vec<Entity>,
    s: f32,
    wait: f32,
}

#[derive(Resource)]
struct Trains {
    way: Way,
    trains: Vec<Train>,
    rng: GdRng,
}

fn build(
    mut commands: Commands,
    cfg: Res<SceneCfg>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut rng = Rg(GdRng::with_seed(4141));
    let root = commands.spawn((Transform::default(), if cfg.pickup { Visibility::Inherited } else { Visibility::Hidden }, ParkRoot)).id();
    let mut kids: Vec<Entity> = vec![];
    let mut boxm = |commands: &mut Commands, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>, kids: &mut Vec<Entity>, sz: Vec3, pos: Vec3, c: Color| -> Entity {
        let e = commands.spawn((Mesh3d(meshes.add(Cuboid::new(sz.x, sz.y, sz.z))), MeshMaterial3d(mats.add(mat(c, 0.9))), Transform::from_translation(pos))).id();
        kids.push(e);
        e
    };

    let top = SHORE + SAND;
    let lawn_tex = images.add(lawn_image());
    kids.push(
        commands
            .spawn((
                Mesh3d(meshes.add(Plane3d::default().mesh().size(900.0, 450.0 - top))),
                MeshMaterial3d(mats.add(StandardMaterial {
                    base_color_texture: Some(lawn_tex),
                    uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(30.0)),
                    perceptual_roughness: 0.95,
                    ..default()
                })),
                Transform::from_xyz(0.0, -0.008, (450.0 + top) * 0.5),
            ))
            .id(),
    );
    boxm(&mut commands, &mut meshes, &mut mats, &mut kids, Vec3::new(PATH_X.1 - PATH_X.0, 0.03, PATH_W), Vec3::new((PATH_X.0 + PATH_X.1) * 0.5, 0.0, SHORE + SAND + PATH_W * 0.5 + 0.5), Color::srgb(0.5, 0.5, 0.49));

    let sand = Color::srgb(0.74, 0.68, 0.56);
    boxm(&mut commands, &mut meshes, &mut mats, &mut kids, Vec3::new(450.0 - WEST_SHORE, 0.04, SAND + 1.0), Vec3::new((450.0 + WEST_SHORE) * 0.5, 0.0, SHORE + SAND * 0.5), sand);
    boxm(&mut commands, &mut meshes, &mut mats, &mut kids, Vec3::new(SAND + 1.0, 0.04, 450.0 - SHORE), Vec3::new(WEST_SHORE + SAND * 0.5, 0.0, (450.0 + SHORE) * 0.5), sand);
    let mut logs = 0;
    let mut x = WEST_SHORE + SAND + 4.0;
    while x < 150.0 {
        let len = rng.f(6.0, 13.0);
        let r = rng.f(0.28, 0.5);
        let z = SHORE + SAND - rng.f(3.0, 7.0) - if logs % 3 == 1 { 4.0 } else { 0.0 };
        let col = darkened(Color::srgb(0.6, 0.56, 0.5), rng.f(0.0, 0.18));
        let yaw = rng.f(-0.12, 0.12);
        let rotn = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(PI * 0.5);
        let e = commands
            .spawn((
                Mesh3d(meshes.add(Shape::cylinder(r * 0.85, r, len, 10, true).into_mesh())),
                MeshMaterial3d(mats.add(mat(col, 1.0))),
                Transform::from_xyz(x + len * 0.5, r, z).with_rotation(rotn),
            ))
            .id();
        kids.push(e);
        logs += 1;
        x += len + rng.f(1.5, 6.0);
    }
    let sea_m = mats.add(StandardMaterial { base_color: Color::srgb(0.13, 0.28, 0.4), perceptual_roughness: 0.4, reflectance: 0.3, ..default() });
    kids.push(commands.spawn((Mesh3d(meshes.add(Plane3d::default().mesh().size(3000.0, 1300.0))), MeshMaterial3d(sea_m.clone()), Transform::from_xyz(0.0, -0.004, SHORE - 650.0))).id());
    kids.push(commands.spawn((Mesh3d(meshes.add(Plane3d::default().mesh().size(1500.0, 1100.0))), MeshMaterial3d(sea_m), Transform::from_xyz(WEST_SHORE - 750.0, -0.004, SHORE + 550.0))).id());

    let natural = vu_sim::fixes::natural_conifers();
    let mut tr = Trees { spray: vec![], leaf: vec![], clumps: vec![], trunks: vec![] };
    if natural {
        let plan = natural_plan(&mut rng);
        let lp: Vec<(Vec3, f32, bool)> = plan.iter().map(|t| (t.0, t.1, true)).collect();
        for i in 0..plan.len() {
            let light = tree_light(&lp, i);
            conifer_of(&mut rng, &mut tr, plan[i].0, plan[i].1, &light, &SPECIES[plan[i].2], plan[i].3);
        }
    } else {
        let mut plan: Vec<(Vec3, f32, bool)> = vec![];
        for _ in 0..170 {
            let x = rng.f(HL + 24.0, HL + 120.0);
            let z = rng.f(SHORE + SAND + 8.0, HW + 45.0);
            let h = rng.f(24.0, 44.0);
            plan.push((Vec3::new(x, 0.0, z), h, true));
        }
        for _ in 0..18 {
            let x = rng.f(HL + 12.0, HL + 22.0);
            let z = rng.f(-30.0, 40.0);
            let h = rng.f(10.0, 16.0);
            plan.push((Vec3::new(x, 0.0, z), h, false));
        }
        for i in 0..plan.len() {
            let light = tree_light(&plan, i);
            if plan[i].2 {
                conifer(&mut rng, &mut tr, plan[i].0, plan[i].1, &light);
            } else {
                maple(&mut rng, &mut tr, plan[i].0, plan[i].1, &light);
            }
        }
    }

    let mut city: Vec<(Mat3, Vec3, Color)> = vec![];
    let tower_cols = [Color::srgb(0.9, 0.9, 0.87), Color::srgb(0.82, 0.83, 0.82), Color::srgb(0.55, 0.68, 0.72), Color::srgb(0.95, 0.92, 0.85)];
    for _ in 0..110 {
        let tall = rng.u() < 0.55;
        let h = if tall { rng.f(32.0, 110.0) } else { rng.f(10.0, 26.0) };
        let w = rng.f(10.0, 18.0);
        let x = rng.f(-1150.0, -720.0);
        let z = rng.f(-320.0, 280.0);
        let col = tower_cols[rng.i(0, 3) as usize];
        city.push((Mat3::from_diagonal(Vec3::new(w, h, w * rng.f(0.7, 1.2))), Vec3::new(x, h * 0.5, z), col));
    }
    let low_cols = [Color::srgb(0.78, 0.76, 0.72), Color::srgb(0.66, 0.64, 0.6), Color::srgb(0.72, 0.7, 0.62), Color::srgb(0.58, 0.6, 0.62)];
    for _ in 0..90 {
        let h = rng.f(6.0, 18.0);
        let w = rng.f(12.0, 26.0);
        let x = rng.f(-700.0, 700.0);
        let z = rng.f(430.0, 560.0);
        let col = low_cols[rng.i(0, 3) as usize];
        city.push((Mat3::from_diagonal(Vec3::new(w, h, w * rng.f(0.6, 1.0))), Vec3::new(x, h * 0.5, z), col));
    }

    let bags = [Color::srgb(0.15, 0.2, 0.5), Color::srgb(0.6, 0.15, 0.12), Color::srgb(0.1, 0.1, 0.1), Color::srgb(0.2, 0.45, 0.3), Color::srgb(0.75, 0.6, 0.2)];
    for k in 0..12 {
        let x = rng.f(-22.0, 22.0);
        let z = -(HW + rng.f(4.2, 5.5));
        let e = boxm(&mut commands, &mut meshes, &mut mats, &mut kids, Vec3::new(0.55, 0.3, 0.32), Vec3::new(x, 0.15, z), bags[k % bags.len()]);
        commands.entity(e).insert(Transform::from_xyz(x, 0.15, z).with_rotation(Quat::from_rotation_y(rng.f(0.0, PI))));
        if k % 3 == 0 {
            kids.push(
                commands
                    .spawn((
                        Mesh3d(meshes.add(Shape::cylinder(0.04, 0.04, 0.24, 8, true).into_mesh())),
                        MeshMaterial3d(mats.add(mat(Color::srgb(0.3, 0.6, 0.85), 0.4))),
                        Transform::from_xyz(x + 0.5, 0.12, z + 0.2),
                    ))
                    .id(),
            );
        }
    }
    boxm(&mut commands, &mut meshes, &mut mats, &mut kids, Vec3::new(2.0, 0.08, 0.45), Vec3::new(-30.0, 0.45, -(HW + 6.0)), Color::srgb(0.45, 0.3, 0.18));
    for lx in [-30.8f32, -29.2] {
        boxm(&mut commands, &mut meshes, &mut mats, &mut kids, Vec3::new(0.08, 0.45, 0.4), Vec3::new(lx, 0.22, -(HW + 6.0)), Color::srgb(0.2, 0.2, 0.2));
    }

    let card_mat = |tex: Handle<Image>| StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex),
        alpha_mode: AlphaMode::Mask(0.5),
        cull_mode: None,
        double_sided: true,
        perceptual_roughness: 0.9,
        ..default()
    };
    let stamp = |items: &[(Mat3, Vec3, Color)], shape: &Shape| {
        let mut b = Builder::default();
        for (m, o, c) in items {
            b.add(shape, *m, *o, *c);
        }
        b.build()
    };
    let spray_t = images.add(spray_image());
    let leaf_t = images.add(leaf_image());
    let city_t = images.add(city_image());
    let noise = Noise::new(5, 1.6, 1);
    let clump_shape = Shape::bumpy_sphere(22, 14, |v| {
        1.0 + 0.3 * noise.n3([v.x * 1.3, v.y * 1.3, v.z * 1.3]) + 0.12 * noise.n3([v.x * 4.1 + 7.0, v.y * 4.1 + 3.0, v.z * 4.1 + 1.0])
    });
    let mut add_mesh = |commands: &mut Commands, mesh: Mesh, m: StandardMaterial| {
        kids.push(commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(mats.add(m)), Transform::default())).id());
    };
    add_mesh(&mut commands, stamp(&tr.spray, &Shape::quad()), card_mat(spray_t));
    add_mesh(&mut commands, stamp(&tr.leaf, &Shape::quad()), card_mat(leaf_t));
    add_mesh(&mut commands, stamp(&tr.clumps, &clump_shape), vcol(0.9));
    add_mesh(&mut commands, stamp(&tr.trunks, &Shape::cylinder(0.6, 1.0, 1.0, 8, true)), vcol(1.0));
    add_mesh(
        &mut commands,
        stamp(&city, &Shape::cuboid()),
        StandardMaterial { base_color: Color::WHITE, base_color_texture: Some(city_t), uv_transform: bevy::math::Affine2::from_scale(Vec2::new(3.0, 8.0)), perceptual_roughness: 0.5, ..default() },
    );
    eprintln!(
        "vu_view: park trees: {} sprays, {} leaf cards, {} clumps, {} trunks; {} buildings; {} triangles in the trees",
        tr.spray.len(), tr.leaf.len(), tr.clumps.len(), tr.trunks.len(), city.len(),
        (tr.spray.len() + tr.leaf.len()) * 2 + tr.clumps.len() * 616 + tr.trunks.len() * 32
    );

    let pts = [
        Vec3::new(720.0, 10.0, GUIDE_Z + 30.0),
        Vec3::new(320.0, 9.0, GUIDE_Z + 2.0),
        Vec3::new(0.0, 9.0, GUIDE_Z),
        Vec3::new(-220.0, 9.0, GUIDE_Z + 4.0),
        Vec3::new(-520.0, 12.0, GUIDE_Z + 40.0),
        Vec3::new(-920.0, 14.0, GUIDE_Z + 90.0),
    ];
    let way = Way::new(&pts);
    let concrete = Color::srgb(0.7, 0.7, 0.68);
    let beam = [
        Vec2::new(-2.5, -DECK_D), Vec2::new(2.5, -DECK_D), Vec2::new(DECK_W * 0.5, -0.3), Vec2::new(DECK_W * 0.5, 0.9),
        Vec2::new(DECK_W * 0.5 - 0.25, 0.9), Vec2::new(DECK_W * 0.5 - 0.25, 0.0), Vec2::new(-DECK_W * 0.5 + 0.25, 0.0),
        Vec2::new(-DECK_W * 0.5 + 0.25, 0.9), Vec2::new(-DECK_W * 0.5, 0.9), Vec2::new(-DECK_W * 0.5, -0.3),
    ];
    let mut sb = Builder::default();
    sweep(&mut sb, &way, &beam, true, concrete);
    for side in [-1.0f32, 1.0] {
        sweep(&mut sb, &way, &[Vec2::new(side * TRACK + 0.8, 0.12), Vec2::new(side * TRACK - 0.8, 0.12)], false, Color::srgb(0.27, 0.26, 0.25));
    }
    kids.push(
        commands
            .spawn((
                Mesh3d(meshes.add(sb.build())),
                MeshMaterial3d(mats.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.85, cull_mode: None, double_sided: true, ..default() })),
                Transform::default(),
            ))
            .id(),
    );
    let mut piers = Builder::default();
    let cube = Shape::cuboid();
    let mut s = PIER_EVERY * 0.5;
    while s < way.length {
        let (at, x, y, z) = way.frame(s);
        let topy = at.y - DECK_D;
        piers.add(&cube, Mat3::from_diagonal(Vec3::new(1.7, topy + 1.0, 1.7)), Vec3::new(at.x, (topy - 1.0) * 0.5, at.z), darkened(concrete, 0.08));
        piers.add(&cube, Mat3::from_cols(x, y, z) * Mat3::from_diagonal(Vec3::new(4.4, 1.1, 2.0)), Vec3::new(at.x, topy - 0.55, at.z), concrete);
        s += PIER_EVERY;
    }
    kids.push(commands.spawn((Mesh3d(meshes.add(piers.build())), MeshMaterial3d(mats.add(vcol(0.85))), Transform::default())).id());

    let mut trng = GdRng::with_seed(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1));
    let mut trains = vec![];
    for w in [1, -1] {
        let mut cars = vec![];
        for c in 0..CARS {
            let car = spawn_car(&mut commands, &mut meshes, &mut mats, &mut images, c == 0, c == CARS - 1, if w > 0 { "WATERFRONT" } else { "KING GEORGE" });
            kids.push(car);
            cars.push(car);
        }
        trains.push(Train { way: w, cars, s: -1.0, wait: trng.randf_range(10.0, 60.0) as f32 });
    }
    if let Some(v) = std::env::var("VU_TRAIN").ok().and_then(|v| v.parse::<f32>().ok()) {
        trains[0].s = v;
        trains[0].wait = 0.0;
    }
    if let Some(v) = std::env::var("VU_TRAIN_E").ok().and_then(|v| v.parse::<f32>().ok()) {
        trains[1].s = v;
        trains[1].wait = 0.0;
    }
    let mut res = Trains { way, trains, rng: trng };
    let mut pending: Vec<(Entity, Transform, bool)> = vec![];
    for tr in res.trains.iter() {
        place_train(&res.way, tr, &mut pending);
    }
    for (e, t, v) in pending {
        commands.entity(e).insert((t, if v { Visibility::Inherited } else { Visibility::Hidden }));
    }
    let _ = &mut res;
    commands.insert_resource(res);
    commands.entity(root).add_children(&kids);
}

fn sweep(b: &mut Builder, way: &Way, shape: &[Vec2], closed: bool, colour: Color) {
    let step = 2.0;
    let n = (way.length / step).ceil() as usize;
    let edges = if closed { shape.len() } else { shape.len() - 1 };
    let mut prev: Vec<Vec3> = vec![];
    for k in 0..=n {
        let (at, x, y, _) = way.frame((k as f32 * step).min(way.length));
        let ring: Vec<Vec3> = shape.iter().map(|q| at + x * q.x + y * q.y).collect();
        if k > 0 {
            for e in 0..edges {
                let e2 = (e + 1) % shape.len();
                let (a0, a1, b0, b1) = (prev[e], prev[e2], ring[e], ring[e2]);
                let nrm = (a1 - a0).cross(b0 - a0).normalize_or_zero();
                let c = darkened(colour, 0.12 * (1.0 - nrm.y.abs()));
                b.tri([a0, a1, b1], [c; 3], Some(nrm));
                b.tri([a0, b1, b0], [c; 3], Some(nrm));
            }
        }
        prev = ring;
    }
}

fn spawn_car(commands: &mut Commands, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, front: bool, back: bool, sign: &str) -> Entity {
    let mut parts: Vec<(Vec3, Vec3, Color)> = vec![
        (Vec3::new(2.65, 2.6, CAR_LEN), Vec3::new(0.0, 1.75, 0.0), Color::srgb(0.94, 0.95, 0.96)),
        (Vec3::new(2.5, 0.45, CAR_LEN - 1.0), Vec3::new(0.0, 0.3, 0.0), Color::srgb(0.3, 0.31, 0.33)),
        (Vec3::new(2.68, 0.85, CAR_LEN - 1.2), Vec3::new(0.0, 2.1, 0.0), Color::srgb(0.12, 0.14, 0.17)),
        (Vec3::new(2.68, 0.22, CAR_LEN - 0.4), Vec3::new(0.0, 1.5, 0.0), Color::srgb(0.1, 0.3, 0.66)),
        (Vec3::new(2.68, 0.07, CAR_LEN - 0.4), Vec3::new(0.0, 1.33, 0.0), Color::srgb(0.96, 0.78, 0.12)),
    ];
    let mut ends = vec![];
    if front {
        ends.push(1.0f32);
    }
    if back {
        ends.push(-1.0);
    }
    for e in ends.clone() {
        parts.push((Vec3::new(2.2, 1.1, 0.1), Vec3::new(0.0, 2.05, e * CAR_LEN * 0.5), Color::srgb(0.08, 0.09, 0.11)));
    }
    let car = commands.spawn((Transform::default(), Visibility::Hidden)).id();
    for (sz, pos, c) in parts {
        let e = commands
            .spawn((
                Mesh3d(meshes.add(Cuboid::new(sz.x, sz.y, sz.z))),
                MeshMaterial3d(mats.add(mat(c, 0.45))),
                Transform::from_translation(pos),
                bevy::light::NotShadowCaster,
            ))
            .id();
        commands.entity(car).add_child(e);
    }
    let amber = Color::srgb(1.0, 0.7, 0.15);
    for e in ends.iter() {
        let l = crate::label3d::Label3d { font_size: 56.0, pixel_size: 0.006, modulate: amber, outline_size: 0.0, ..crate::label3d::Label3d::new(sign) };
        let q = crate::label3d::spawn(commands, images, meshes, mats, &l);
        let rot = if *e > 0.0 { 0.0 } else { PI };
        commands.entity(q).insert(Transform::from_xyz(0.0, 2.82, e * (CAR_LEN * 0.5 + 0.06)).with_rotation(Quat::from_rotation_y(rot)));
        commands.entity(car).add_child(q);
    }
    for side in [1.0f32, -1.0] {
        let l = crate::label3d::Label3d { font_size: 64.0, pixel_size: 0.008, modulate: amber, outline_size: 0.0, ..crate::label3d::Label3d::new(sign) };
        let q = crate::label3d::spawn(commands, images, meshes, mats, &l);
        commands.entity(q).insert(
            Transform::from_xyz(side * 1.35, 2.75, 0.0).with_rotation(Quat::from_rotation_y(side * PI * 0.5)),
        );
        commands.entity(car).add_child(q);
    }
    car
}

fn place_train(way: &Way, tr: &Train, out: &mut Vec<(Entity, Transform, bool)>) {
    for (i, &car) in tr.cars.iter().enumerate() {
        let run = tr.s - (i as f32 * (CAR_LEN + CAR_GAP) + CAR_LEN * 0.5);
        let mid = if tr.way > 0 { run } else { way.length - run };
        let vis = tr.s >= 0.0 && mid > CAR_LEN * 0.5 && mid < way.length - CAR_LEN * 0.5;
        if !vis {
            out.push((car, Transform::default(), false));
            continue;
        }
        let (at, x, y, z) = way.frame(mid);
        let (wx, wy, wz) = if tr.way > 0 { (x, y, z) } else { (-x, y, -z) };
        let q = Quat::from_mat3(&Mat3::from_cols(wy.cross(wz), wy, wz));
        out.push((car, Transform::from_translation(at + wx * TRACK + y * 0.2).with_rotation(q), true));
    }
}

fn update_trains(time: Res<Time>, trains: Option<ResMut<Trains>>, mut commands: Commands) {
    let Some(mut t) = trains else { return };
    let dt = time.delta_secs();
    let length = t.way.length;
    let mut rng_draws: Vec<f32> = vec![];
    for tr in t.trains.iter_mut() {
        if tr.s < 0.0 {
            tr.wait -= dt;
            if tr.wait <= 0.0 {
                tr.s = 0.0;
            }
        } else {
            tr.s += TRAIN_SPEED * dt;
            if tr.s - CARS as f32 * (CAR_LEN + CAR_GAP) > length {
                tr.s = -1.0;
                rng_draws.push(0.0);
                tr.wait = f32::NAN;
            }
        }
    }
    for tr in 0..t.trains.len() {
        if t.trains[tr].wait.is_nan() {
            let w = t.rng.randf_range(TRAIN_GAP[0] as f64, TRAIN_GAP[1] as f64) as f32;
            t.trains[tr].wait = w;
        }
    }
    let mut pending = vec![];
    for tr in t.trains.iter() {
        place_train(&t.way, tr, &mut pending);
    }
    if std::env::var("VU_TRAIN_LOG").is_ok() {
        for (e, tf, v) in &pending {
            eprintln!("vu_view: train car {e:?} visible {v} at {:?} (way length {:.0}, s {:?})", tf.translation, t.way.length, t.trains.iter().map(|x| x.s).collect::<Vec<_>>());
            break;
        }
    }
    for (e, tf, v) in pending {
        commands.entity(e).insert((tf, if v { Visibility::Inherited } else { Visibility::Hidden }));
    }
}

#[cfg(test)]
mod forest_tests {
    use super::*;

    #[test]
    fn the_forest_is_clustered_irregular_conifers_that_do_not_overlap() {
        let plan = natural_plan(&mut Rg(GdRng::with_seed(4141)));
        assert!((60..=220).contains(&plan.len()), "{} trees", plan.len());
        for (i, a) in plan.iter().enumerate() {
            for b in &plan[i + 1..] {
                assert!(Vec2::new(a.0.x - b.0.x, a.0.z - b.0.z).length() >= 3.4 - 1e-3, "two trees on top of each other");
            }
            assert!(a.1 >= 9.0 && a.1 <= 46.0 * 1.1 + 0.01, "height {}", a.1);
        }
        for sp in 0..3 {
            assert!(plan.iter().any(|t| t.2 == sp), "species {sp} missing");
        }
        let mut xs: Vec<i32> = plan.iter().map(|t| (t.0.x * 2.0).round() as i32).collect();
        xs.sort();
        xs.dedup();
        assert!(xs.len() > plan.len() / 2, "an even grid? {} distinct of {}", xs.len(), plan.len());
        let near: Vec<f32> = plan
            .iter()
            .enumerate()
            .map(|(i, a)| plan.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, b)| Vec2::new(a.0.x - b.0.x, a.0.z - b.0.z).length()).fold(1e9, f32::min))
            .collect();
        let close = near.iter().filter(|&&d| d < 6.0).count();
        assert!(close * 10 >= near.len() * 7, "clusters: {close} of {} trees within 6 m of another", near.len());
        assert!(plan.iter().filter(|t| t.0.x > HL + 70.0).all(|t| t.3 < 1.0));
        assert!(plan.iter().filter(|t| t.0.x <= HL + 70.0).all(|t| t.3 == 1.0));
        let again = natural_plan(&mut Rg(GdRng::with_seed(4141)));
        assert_eq!(plan.len(), again.len());
    }

    #[test]
    fn the_path_stops_at_the_west_beach() {
        assert!(PATH_X.0 > WEST_SHORE && PATH_X.0 < -HL, "the path's west end {} (the shore {WEST_SHORE})", PATH_X.0);
    }

    #[test]
    fn a_far_conifer_costs_fewer_triangles_than_a_near_one() {
        let count = |lod: f32| {
            let mut tr = Trees { spray: vec![], leaf: vec![], clumps: vec![], trunks: vec![] };
            conifer_of(&mut Rg(GdRng::with_seed(5)), &mut tr, Vec3::ZERO, 36.0, &[1.0; LIGHT_SECTORS], &SPECIES[0], lod);
            tr.spray.len()
        };
        assert!(count(0.55) * 10 < count(1.0) * 7, "far {} near {}", count(0.55), count(1.0));
    }
}
