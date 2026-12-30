// SPDX-License-Identifier: MPL-2.0

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub struct Label3d<'a> {
    pub text: &'a str,
    pub font_size: f32,
    pub pixel_size: f32,
    pub modulate: Color,
    pub outline_size: f32,
    pub outline: Color,
    pub shaded: bool,
    pub double_sided: bool,
    pub max_width: f32,
}

impl<'a> Label3d<'a> {
    pub fn new(text: &'a str) -> Label3d<'a> {
        Label3d { text, font_size: 32.0, pixel_size: 0.005, modulate: Color::WHITE, outline_size: 12.0, outline: Color::BLACK, shaded: false, double_sided: false, max_width: 0.0 }
    }
}

fn faces() -> &'static Vec<Vec<u8>> {
    static F: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    F.get_or_init(|| {
        let dir = crate::athlete::assets_dir().join("fonts");
        ["NotoSans-SemiBold.ttf", "NotoSansSymbols2-Regular.ttf", "NotoSansMath-Regular.ttf"].iter().filter_map(|n| std::fs::read(dir.join(n)).ok()).collect()
    })
}

struct Flat {
    edges: Vec<(f32, f32, f32, f32)>,
    cur: (f32, f32),
    start: (f32, f32),
    k: f32,
    ox: f32,
    oy: f32,
}

impl Flat {
    fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (self.ox + x * self.k, self.oy - y * self.k)
    }
    fn line_to(&mut self, q: (f32, f32)) {
        self.edges.push((self.cur.0, self.cur.1, q.0, q.1));
        self.cur = q;
    }
}

impl ttf_parser::OutlineBuilder for Flat {
    fn move_to(&mut self, x: f32, y: f32) {
        self.cur = self.p(x, y);
        self.start = self.cur;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let q = self.p(x, y);
        Flat::line_to(self, q);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (p0, p1, p2) = (self.cur, self.p(x1, y1), self.p(x, y));
        for i in 1..=8 {
            let t = i as f32 / 8.0;
            let u = 1.0 - t;
            Flat::line_to(self, (u * u * p0.0 + 2.0 * u * t * p1.0 + t * t * p2.0, u * u * p0.1 + 2.0 * u * t * p1.1 + t * t * p2.1));
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (p0, p1, p2, p3) = (self.cur, self.p(x1, y1), self.p(x2, y2), self.p(x, y));
        for i in 1..=10 {
            let t = i as f32 / 10.0;
            let u = 1.0 - t;
            let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            Flat::line_to(self, (a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0, a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1));
        }
    }
    fn close(&mut self) {
        let s = self.start;
        if self.cur != s {
            Flat::line_to(self, s);
        }
    }
}

fn fill(edges: &[(f32, f32, f32, f32)], w: usize, h: usize) -> Vec<f32> {
    const SUB: usize = 4;
    let mut cov = vec![0.0f32; w * h];
    let mut xs: Vec<(f32, i32)> = vec![];
    for row in 0..h * SUB {
        let y = (row as f32 + 0.5) / SUB as f32;
        xs.clear();
        for &(x0, y0, x1, y1) in edges {
            if (y0 <= y && y1 > y) || (y1 <= y && y0 > y) {
                let t = (y - y0) / (y1 - y0);
                xs.push((x0 + t * (x1 - x0), if y1 > y0 { 1 } else { -1 }));
            }
        }
        xs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut wind = 0;
        for i in 0..xs.len() {
            let before = wind;
            wind += xs[i].1;
            if before == 0 && wind != 0 {
                let mut w2 = wind;
                let mut j = i + 1;
                while j < xs.len() {
                    w2 += xs[j].1;
                    if w2 == 0 {
                        break;
                    }
                    j += 1;
                }
                if j >= xs.len() {
                    break;
                }
                let (a, b) = (xs[i].0.max(0.0), xs[j].0.min(w as f32));
                if b > a {
                    let py = row / SUB;
                    let (ia, ib) = (a.floor() as usize, (b.ceil() as usize).min(w));
                    for px in ia..ib {
                        let o = (b.min(px as f32 + 1.0) - a.max(px as f32)).max(0.0);
                        cov[py * w + px] += o / SUB as f32;
                    }
                }
            }
        }
    }
    cov
}

fn render(text: &str, fs: f32, pad: usize) -> (Vec<f32>, usize, usize) {
    let fonts = faces();
    let main = ttf_parser::Face::parse(&fonts[0], 0).expect("font");
    let k = fs / main.units_per_em() as f32;
    let (asc, desc) = (main.ascender() as f32 * k, -(main.descender() as f32) * k);
    let mut pen = 0.0f32;
    let mut glyphs = vec![];
    let mut last: Option<ttf_parser::GlyphId> = None;
    for ch in text.chars() {
        let mut done = false;
        for (fi, d) in fonts.iter().enumerate() {
            let Ok(f) = ttf_parser::Face::parse(d, 0) else { continue };
            if let Some(g) = f.glyph_index(ch) {
                let kk = f.units_per_em() as f32;
                if fi == 0 {
                    if let (Some(l), Some(kern)) = (last, f.tables().kern) {
                        for st in kern.subtables {
                            if let Some(v) = st.glyphs_kerning(l, g) {
                                pen += v as f32 * fs / kk;
                            }
                        }
                    }
                }
                glyphs.push((fi, g, pen));
                pen += f.glyph_hor_advance(g).unwrap_or(0) as f32 * fs / kk;
                last = if fi == 0 { Some(g) } else { None };
                done = true;
                break;
            }
        }
        if !done {
            pen += fs * 0.5;
            last = None;
        }
    }
    let w = pen.ceil() as usize + pad * 2;
    let h = (asc + desc).ceil() as usize + pad * 2;
    let mut flat = Flat { edges: vec![], cur: (0.0, 0.0), start: (0.0, 0.0), k, ox: 0.0, oy: 0.0 };
    for (fi, g, x) in glyphs {
        let f = ttf_parser::Face::parse(&fonts[fi], 0).unwrap();
        flat.k = fs / f.units_per_em() as f32;
        flat.ox = x + pad as f32;
        flat.oy = asc + pad as f32;
        f.outline_glyph(g, &mut flat);
    }
    (fill(&flat.edges, w, h), w, h)
}

fn mips(w: usize, h: usize, a: &[f32]) -> (Vec<u8>, u32) {
    let (mut data, mut levels) = (vec![], 0u32);
    let (mut cw, mut ch, mut cur) = (w, h, a.to_vec());
    loop {
        for v in &cur {
            data.extend_from_slice(&[255, 255, 255, (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8]);
        }
        levels += 1;
        if cw == 1 && ch == 1 {
            break;
        }
        let (nw, nh) = ((cw / 2).max(1), (ch / 2).max(1));
        let mut nx = vec![0.0f32; nw * nh];
        for y in 0..nh {
            for x in 0..nw {
                let (x0, y0) = ((x * 2).min(cw - 1), (y * 2).min(ch - 1));
                let (x1, y1) = ((x * 2 + 1).min(cw - 1), (y * 2 + 1).min(ch - 1));
                nx[y * nw + x] = 0.25 * (cur[y0 * cw + x0] + cur[y0 * cw + x1] + cur[y1 * cw + x0] + cur[y1 * cw + x1]);
            }
        }
        cur = nx;
        cw = nw;
        ch = nh;
    }
    (data, levels)
}

fn dilate(a: &[f32], w: usize, h: usize, r: f32) -> Vec<f32> {
    let n = r.ceil() as i32;
    let mut out = vec![0.0f32; w * h];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mut m = 0.0f32;
            for dy in -n..=n {
                for dx in -n..=n {
                    let d = ((dx * dx + dy * dy) as f32).sqrt();
                    if d <= r + 0.5 {
                        let (sx, sy) = (x + dx, y + dy);
                        if sx >= 0 && sy >= 0 && sx < w as i32 && sy < h as i32 {
                            m = m.max(a[sy as usize * w + sx as usize] * (r + 0.5 - d).clamp(0.0, 1.0));
                        }
                    }
                }
            }
            out[y as usize * w + x as usize] = m;
        }
    }
    out
}

type Key = (String, u32, u32, [u8; 8]);
fn cache() -> &'static Mutex<HashMap<Key, (Handle<Image>, usize, usize)>> {
    static C: OnceLock<Mutex<HashMap<Key, (Handle<Image>, usize, usize)>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn fit_pixel(pixel_size: f32, w: usize, max_width: f32) -> f32 {
    if max_width > 0.0 && w > 0 { pixel_size.min(max_width / w as f32) } else { pixel_size }
}

pub fn spawn(commands: &mut Commands, images: &mut Assets<Image>, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>, l: &Label3d) -> Entity {
    let ocol = l.outline.to_srgba();
    let tcol = if l.outline_size > 0.0 { l.modulate.to_srgba() } else { Color::WHITE.to_srgba() };
    let key: Key = (l.text.to_string(), l.font_size.to_bits(), l.outline_size.to_bits(), [(ocol.red * 255.0) as u8, (ocol.green * 255.0) as u8, (ocol.blue * 255.0) as u8, (tcol.red * 255.0) as u8, (tcol.green * 255.0) as u8, (tcol.blue * 255.0) as u8, 0, 0]);
    let hit = cache().lock().unwrap().get(&key).cloned();
    let (handle, w, h) = if let Some(v) = hit {
        v
    } else {
        let pad = (l.outline_size.ceil() as usize + 2).max(2);
        let (cov, w, h) = render(l.text, l.font_size, pad);
        let (data, levels) = if l.outline_size > 0.0 {
            let o = dilate(&cov, w, h, l.outline_size);
            let mut combined = vec![0.0f32; w * h];
            for i in 0..w * h {
                combined[i] = o[i].max(cov[i]);
            }
            let (mut d, lv) = mips(w, h, &combined);
            let (mut cw, mut ch, mut cur, mut off) = (w, h, cov.clone(), 0usize);
            let mut comb = combined.clone();
            for _ in 0..lv {
                for i in 0..cw * ch {
                    let t = if comb[i] > 1e-5 { (cur[i] / comb[i]).clamp(0.0, 1.0) } else { 1.0 };
                    d[off + i * 4] = (255.0 * (ocol.red + (tcol.red - ocol.red) * t)) as u8;
                    d[off + i * 4 + 1] = (255.0 * (ocol.green + (tcol.green - ocol.green) * t)) as u8;
                    d[off + i * 4 + 2] = (255.0 * (ocol.blue + (tcol.blue - ocol.blue) * t)) as u8;
                }
                off += cw * ch * 4;
                let (nw, nh) = ((cw / 2).max(1), (ch / 2).max(1));
                let down = |a: &[f32]| {
                    let mut nx = vec![0.0f32; nw * nh];
                    for y in 0..nh {
                        for x in 0..nw {
                            let (x0, y0) = ((x * 2).min(cw - 1), (y * 2).min(ch - 1));
                            let (x1, y1) = ((x * 2 + 1).min(cw - 1), (y * 2 + 1).min(ch - 1));
                            nx[y * nw + x] = 0.25 * (a[y0 * cw + x0] + a[y0 * cw + x1] + a[y1 * cw + x0] + a[y1 * cw + x1]);
                        }
                    }
                    nx
                };
                cur = down(&cur);
                comb = down(&comb);
                cw = nw;
                ch = nh;
            }
            (d, lv)
        } else {
            mips(w, h, &cov)
        };
        let size = Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 };
        let mut img = Image::new_fill(size, TextureDimension::D2, &[0, 0, 0, 0], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
        img.data = Some(data);
        img.texture_descriptor.mip_level_count = levels;
        img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::ClampToEdge,
            address_mode_v: ImageAddressMode::ClampToEdge,
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            anisotropy_clamp: 8,
            ..default()
        });
        let hd = images.add(img);
        cache().lock().unwrap().insert(key, (hd.clone(), w, h));
        (hd, w, h)
    };
    let px = fit_pixel(l.pixel_size, w, l.max_width);
    let mesh = meshes.add(Rectangle::new(w as f32 * px, h as f32 * px));
    let m = mats.add(StandardMaterial {
        base_color: if l.outline_size > 0.0 { Color::WHITE } else { l.modulate },
        base_color_texture: Some(handle),
        unlit: !l.shaded,
        alpha_mode: AlphaMode::Blend,
        cull_mode: if l.double_sided { None } else { Some(bevy::render::render_resource::Face::Back) },
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        ..default()
    });
    commands.spawn((Mesh3d(mesh), MeshMaterial3d(m), bevy::light::NotShadowCaster, Transform::default())).id()
}
