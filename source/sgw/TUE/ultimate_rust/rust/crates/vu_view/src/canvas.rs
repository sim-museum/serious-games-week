// SPDX-License-Identifier: MPL-2.0

use crate::{VIEW_H, VIEW_W};
use bevy::asset::RenderAssetUsages;
use bevy::camera::ClearColorConfig;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::sprite_render::{AlphaMode2d, ColorMaterial, MeshMaterial2d};
use bevy::text::{FontSource, FontSize};
use bevy::window::PrimaryWindow;
use std::collections::HashMap;

pub const DESIGN: Vec2 = Vec2::new(VIEW_W as f32, VIEW_H as f32);
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub const BASELINE_EM: f32 = 1.0;

#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanvasSet {
    Begin,
    Draw,
    Flush,
}

pub struct CanvasPlugin;

impl Plugin for CanvasPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Canvas::new())
            .configure_sets(Update, (CanvasSet::Begin, CanvasSet::Draw, CanvasSet::Flush).chain())
            .add_systems(Startup, setup)
            .add_systems(Update, (begin.in_set(CanvasSet::Begin), flush.in_set(CanvasSet::Flush)));
    }
}

pub fn overlay_camera(target: Option<bevy::camera::RenderTarget>) -> impl Bundle {
    (
        Camera2d,
        bevy::camera::Hdr,
        Camera { order: 10, clear_color: ClearColorConfig::None, ..default() },
        target.unwrap_or_default(),
        OverlayCam,
    )
}

#[derive(Component)]
pub struct OverlayCam;

#[derive(Resource)]
pub struct CanvasHandles {
    mesh: Handle<Mesh>,
    fonts: Vec<Handle<Font>>,
}

#[derive(Component)]
struct Shapes;

#[derive(Component, Default)]
struct Slot {
    text: String,
    size: f32,
    col: Color,
}

struct TextCmd {
    x: f32,
    y: f32,
    text: String,
    size: f32,
    col: Color,
}

struct Metrics {
    faces: Vec<(Vec<u8>, u16)>,
    cache: HashMap<char, f32>,
}

impl Metrics {
    fn load() -> Metrics {
        let dir = crate::athlete::assets_dir().join("fonts");
        let faces = ["NotoSans-SemiBold.ttf", "NotoSansSymbols2-Regular.ttf", "NotoSansMath-Regular.ttf"]
            .iter()
            .filter_map(|n| std::fs::read(dir.join(n)).ok())
            .map(|d| {
                let upm = ttf_parser::Face::parse(&d, 0).map(|f| f.units_per_em()).unwrap_or(1000);
                (d, upm)
            })
            .collect();
        Metrics { faces, cache: HashMap::new() }
    }
    fn adv(&mut self, c: char) -> f32 {
        if let Some(w) = self.cache.get(&c) {
            return *w;
        }
        let mut w = 0.55;
        for (d, upm) in &self.faces {
            if let Ok(f) = ttf_parser::Face::parse(d, 0) {
                if let Some(g) = f.glyph_index(c) {
                    w = f.glyph_hor_advance(g).unwrap_or(550) as f32 / *upm as f32;
                    break;
                }
            }
        }
        self.cache.insert(c, w);
        w
    }
}

pub const MIN_LAYOUT: Vec2 = Vec2::new(1000.0, 660.0);

static TEXT_SCALE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3f80_0000);

pub fn set_text_scale(k: f64) {
    TEXT_SCALE.store((k as f32).clamp(0.7, 2.0).to_bits(), std::sync::atomic::Ordering::Relaxed);
}

pub fn text_scale() -> f32 {
    f32::from_bits(TEXT_SCALE.load(std::sync::atomic::Ordering::Relaxed))
}

pub fn ui_scale(px: Vec2) -> f32 {
    ui_scale_for(px, text_scale())
}

pub fn ui_scale_for(px: Vec2, k: f32) -> f32 {
    let fit = (px.x / DESIGN.x).min(px.y / DESIGN.y);
    let most = (px.x / MIN_LAYOUT.x).min(px.y / MIN_LAYOUT.y);
    (fit * k).min(most).max(0.05)
}

#[cfg(test)]
mod scale_tests {
    use super::*;

    #[test]
    fn text_size_scales_the_layers_and_keeps_room_to_lay_out() {
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        assert!(near(ui_scale_for(Vec2::new(1600.0, 900.0), 1.0), 1.0));
        assert!(near(ui_scale_for(Vec2::new(1600.0, 900.0), 1.3), 1.3));
        assert!(near(ui_scale_for(Vec2::new(1600.0, 900.0), 2.0), 900.0 / 660.0));
        assert!(near(ui_scale_for(Vec2::new(1600.0, 900.0), 0.7), 0.7));
        assert!(near(ui_scale_for(Vec2::new(2560.0, 1440.0), 1.0), 1.6));
        assert!(near(ui_scale_for(Vec2::new(1280.0, 720.0), 1.0), 0.8));
        for px in [Vec2::new(1280.0, 720.0), Vec2::new(1600.0, 900.0), Vec2::new(3840.0, 2160.0), Vec2::new(1024.0, 768.0)] {
            let v = px / ui_scale_for(px, 2.0);
            assert!(v.x >= MIN_LAYOUT.x - 0.5 && v.y >= MIN_LAYOUT.y - 0.5, "{px:?} leaves {v:?}");
        }
    }
}

pub fn text_scale_allowed(px: Vec2) -> f32 {
    let fit = (px.x / DESIGN.x).min(px.y / DESIGN.y).max(0.05);
    ui_scale(px) / fit
}

#[derive(Resource)]
pub struct Canvas {
    pub px: Vec2,
    pub scale: f32,
    pub size: Vec2,
    pos: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u32>,
    texts: Vec<TextCmd>,
    xf: (Vec2, f32),
    metrics: Metrics,
    pool: Vec<Entity>,
    pub drawn: Vec<String>,
    pub keep: Vec<Rect>,
}

impl Canvas {
    fn new() -> Canvas {
        let mut c = Canvas {
            px: DESIGN,
            scale: 1.0,
            size: DESIGN,
            pos: vec![],
            col: vec![],
            idx: vec![],
            texts: vec![],
            xf: (Vec2::ZERO, 1.0),
            metrics: Metrics::load(),
            pool: vec![],
            drawn: vec![],
            keep: vec![],
        };
        c.set_px(DESIGN);
        c
    }

    #[cfg(test)]
    pub fn for_test() -> Canvas {
        Canvas::new()
    }

    #[cfg(test)]
    pub fn texts(&self) -> Vec<String> {
        self.texts.iter().map(|t| t.text.clone()).collect()
    }

    fn set_px(&mut self, px: Vec2) {
        self.px = px;
        self.scale = ui_scale(px);
        self.size = px / self.scale;
    }

    pub fn keep_out(&mut self, at: Vec2, size: Vec2) {
        self.keep.push(Rect::from_corners(at, at + size));
    }

    pub fn place(&mut self, at: Vec2, size: Vec2) -> Option<Vec2> {
        let spot = place_off(&self.keep, self.size, at, size)?;
        self.keep.push(Rect::from_corners(spot, spot + size));
        Some(spot)
    }

    pub fn set_transform(&mut self, offset: Vec2, k: f32) {
        self.xf = (offset, k);
    }
    pub fn transform(&self) -> (Vec2, f32) {
        self.xf
    }

    fn world(&self, p: Vec2) -> [f32; 3] {
        let v = (p * self.xf.1 + self.xf.0) * self.scale;
        [v.x - self.px.x * 0.5, self.px.y * 0.5 - v.y, 0.0]
    }

    fn push_tri(&mut self, a: Vec2, b: Vec2, c: Vec2, col: Color) {
        let n = self.pos.len() as u32;
        let l = col.to_linear();
        let dark = l.red.max(l.green).max(l.blue) < 0.01;
        let al = if dark && l.alpha < 1.0 { 1.0 - (1.0 - l.alpha).powf(2.2) } else { l.alpha };
        let cv = [l.red, l.green, l.blue, al];
        for p in [a, b, c] {
            let w = self.world(p);
            self.pos.push(w);
            self.col.push(cv);
        }
        self.idx.extend([n, n + 1, n + 2]);
    }

    pub fn rect(&mut self, pos: Vec2, size: Vec2, col: Color) {
        let (a, b, c, d) = (pos, pos + Vec2::new(size.x, 0.0), pos + size, pos + Vec2::new(0.0, size.y));
        self.push_tri(a, b, c, col);
        self.push_tri(a, c, d, col);
    }

    pub fn rect_outline(&mut self, pos: Vec2, size: Vec2, col: Color, width: f32) {
        let h = width * 0.5;
        let p = [pos, pos + Vec2::new(size.x, 0.0), pos + size, pos + Vec2::new(0.0, size.y)];
        self.rect(Vec2::new(pos.x - h, pos.y - h), Vec2::new(size.x + width, width), col);
        self.rect(Vec2::new(pos.x - h, p[3].y - h), Vec2::new(size.x + width, width), col);
        self.rect(Vec2::new(pos.x - h, pos.y + h), Vec2::new(width, size.y - width), col);
        self.rect(Vec2::new(p[1].x - h, pos.y + h), Vec2::new(width, size.y - width), col);
    }

    pub fn line(&mut self, a: Vec2, b: Vec2, col: Color, width: f32) {
        let d = b - a;
        if d.length_squared() < 1e-9 {
            return;
        }
        let n = Vec2::new(-d.y, d.x).normalize() * (width.max(0.5) * 0.5);
        self.push_tri(a - n, a + n, b + n, col);
        self.push_tri(a - n, b + n, b - n, col);
    }

    pub fn polyline(&mut self, pts: &[Vec2], col: Color, width: f32) {
        for w in pts.windows(2) {
            self.line(w[0], w[1], col, width);
        }
    }

    pub fn circle(&mut self, c: Vec2, r: f32, col: Color) {
        let n = ((r * self.scale * 1.5) as usize).clamp(12, 64);
        for i in 0..n {
            let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
            self.push_tri(c, c + Vec2::new(a0.cos(), a0.sin()) * r, c + Vec2::new(a1.cos(), a1.sin()) * r, col);
        }
    }

    pub fn arc(&mut self, c: Vec2, r: f32, start: f32, end: f32, points: usize, col: Color, width: f32) {
        let n = points.max(3);
        let mut prev = c + Vec2::new(start.cos(), start.sin()) * r;
        for i in 1..=n {
            let a = start + (end - start) * i as f32 / n as f32;
            let q = c + Vec2::new(a.cos(), a.sin()) * r;
            self.line(prev, q, col, width);
            prev = q;
        }
    }

    pub fn polygon(&mut self, pts: &[Vec2], col: Color) {
        for i in 1..pts.len().saturating_sub(1) {
            self.push_tri(pts[0], pts[i], pts[i + 1], col);
        }
    }

    pub fn text_width(&mut self, text: &str, fs: f32) -> f32 {
        text.chars().map(|c| self.metrics.adv(c)).sum::<f32>() * fs
    }

    pub fn string(&mut self, pos: Vec2, text: &str, align: Align, width: f32, fs: f32, col: Color) {
        if text.is_empty() || col.alpha() <= 0.0 {
            return;
        }
        let tw = self.text_width(text, fs);
        let x = if width > 0.0 {
            match align {
                Align::Left => pos.x,
                Align::Center => pos.x + (width - tw) * 0.5,
                Align::Right => pos.x + width - tw,
            }
        } else {
            pos.x
        };
        let k = self.xf.1;
        let at = Vec2::new(x, pos.y) * k + self.xf.0;
        self.texts.push(TextCmd { x: at.x, y: at.y, text: text.to_string(), size: fs * k, col });
    }

    pub fn multiline(&mut self, pos: Vec2, text: &str, align: Align, width: f32, fs: f32, max_lines: usize, col: Color) {
        let lines = self.wrap(text, width, fs);
        for (i, l) in lines.iter().take(max_lines).enumerate() {
            self.string(pos + Vec2::new(0.0, i as f32 * fs * 1.36), l, align, width, fs, col);
        }
    }

    pub fn wrap(&mut self, text: &str, width: f32, fs: f32) -> Vec<String> {
        let mut lines = vec![];
        for para in text.split('\n') {
            let mut line = String::new();
            for word in para.split(' ').filter(|w| !w.is_empty()) {
                let tryl = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if !line.is_empty() && self.text_width(&tryl, fs) > width {
                    lines.push(std::mem::take(&mut line));
                    line = word.to_string();
                } else {
                    line = tryl;
                }
            }
            lines.push(line);
        }
        lines
    }

    pub fn fit(&mut self, pos: Vec2, text: &str, align: Align, width: f32, fs: i32, col: Color) {
        const EDGE: f32 = 8.0;
        const MIN_K: f32 = 0.7;
        if text.is_empty() {
            return;
        }
        let (off, sc) = self.xf;
        let sc = if sc > 0.01 { sc } else { 1.0 };
        let gx = pos.x * sc + off.x;
        let vw = self.size.x;
        let (lo, hi) = (EDGE, vw - EDGE);
        let room = if width <= 0.0 {
            if align == Align::Left { (hi - gx) / sc } else { -1.0 }
        } else {
            match align {
                Align::Left => width.min((hi - gx) / sc),
                Align::Center => {
                    let mid = gx + width * 0.5 * sc;
                    width.min(2.0 * (mid - lo).min(hi - mid) / sc)
                }
                Align::Right => width.min((gx + width * sc - lo) / sc),
            }
        };
        let mut f = fs;
        if room > 0.0 {
            let tw = self.text_width(text, fs as f32);
            if tw > room {
                f = ((fs as f32 * room / tw).floor() as i32).max((fs as f32 * MIN_K).ceil() as i32);
            }
        }
        self.string(pos, text, align, width, f as f32, col);
    }
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<ColorMaterial>>, assets: Res<AssetServer>) {
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, Vec::<[f32; 3]>::new())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, Vec::<[f32; 4]>::new())
        .with_inserted_indices(Indices::U32(vec![]));
    let mesh = meshes.add(mesh);
    let mat = mats.add(ColorMaterial { alpha_mode: AlphaMode2d::Blend, ..default() });
    commands.spawn((Mesh2d(mesh.clone()), MeshMaterial2d(mat), Transform::default(), Shapes, bevy::camera::visibility::NoFrustumCulling));
    let fonts = ["NotoSans-SemiBold.ttf", "NotoSansSymbols2-Regular.ttf", "NotoSansMath-Regular.ttf"]
        .iter()
        .map(|n| assets.load::<Font>(format!("fonts/{n}")))
        .collect();
    commands.insert_resource(CanvasHandles { mesh, fonts });
}

fn begin(
    mut cv: ResMut<Canvas>,
    win: Query<&Window, With<PrimaryWindow>>,
    shot: Option<Res<crate::shot::ShotRequest>>,
) {
    let px = if shot.is_some() {
        let (w, h) = crate::shot::size();
        Vec2::new(w as f32, h as f32)
    } else if let Ok(w) = win.single() {
        Vec2::new(w.width(), w.height())
    } else {
        DESIGN
    };
    cv.set_px(px);
    cv.pos.clear();
    cv.col.clear();
    cv.idx.clear();
    cv.texts.clear();
    cv.keep.clear();
    cv.xf = (Vec2::ZERO, 1.0);
}

pub fn place_off(keep: &[Rect], screen: Vec2, at: Vec2, size: Vec2) -> Option<Vec2> {
    const GAP: f32 = 3.0;
    let on_screen = |p: Vec2| p.x >= 0.0 && p.y >= 0.0 && p.x + size.x <= screen.x && p.y + size.y <= screen.y;
    let clamp = |p: Vec2| Vec2::new(p.x.clamp(0.0, (screen.x - size.x).max(0.0)), p.y.clamp(0.0, (screen.y - size.y).max(0.0)));
    let hits = |p: Vec2| -> Vec<Rect> {
        let r = Rect::from_corners(p, p + size);
        keep.iter().filter(|k| !k.inflate(GAP).intersect(r).is_empty()).copied().collect()
    };
    let mut open = vec![clamp(at)];
    let mut seen: Vec<Vec2> = vec![];
    for _ in 0..96 {
        let (i, _) = open.iter().enumerate().min_by(|a, b| a.1.distance_squared(at).total_cmp(&b.1.distance_squared(at)))?;
        let p = open.swap_remove(i);
        seen.push(p);
        let blocking = hits(p);
        if blocking.is_empty() && on_screen(p) {
            return Some(p);
        }
        for k in blocking {
            for q in [
                Vec2::new(p.x, k.max.y + GAP + 0.5),
                Vec2::new(p.x, k.min.y - GAP - 0.5 - size.y),
                Vec2::new(k.min.x - GAP - 0.5 - size.x, p.y),
                Vec2::new(k.max.x + GAP + 0.5, p.y),
            ] {
                if on_screen(q) && !seen.iter().chain(open.iter()).any(|s| s.distance_squared(q) < 0.25) {
                    open.push(q);
                }
            }
        }
    }
    None
}

fn flush(
    mut cv: ResMut<Canvas>,
    h: Res<CanvasHandles>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
    mut slots: Query<(&mut Slot, &mut Text2d, &mut TextFont, &mut TextColor, &mut Transform, &mut Visibility)>,
) {
    if let Some(mut m) = meshes.get_mut(&h.mesh) {
        let pos = std::mem::take(&mut cv.pos);
        let col = std::mem::take(&mut cv.col);
        let idx = std::mem::take(&mut cv.idx);
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos.clone());
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col.clone());
        m.insert_indices(Indices::U32(idx.clone()));
        cv.pos = pos;
        cv.col = col;
        cv.idx = idx;
    }
    let texts = std::mem::take(&mut cv.texts);
    cv.drawn = texts.iter().map(|t| t.text.clone()).collect();
    while cv.pool.len() < texts.len() {
        let e = commands
            .spawn((
                Text2d::new(""),
                TextFont {
                    font: FontSource::List(h.fonts.iter().map(|f| FontSource::Handle(f.clone())).collect()),
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                Anchor::TOP_LEFT,
                Transform::from_xyz(0.0, 0.0, 1.0),
                Visibility::Hidden,
                Slot::default(),
            ))
            .id();
        cv.pool.push(e);
    }
    let (px, scale) = (cv.px, cv.scale);
    for (i, e) in cv.pool.clone().into_iter().enumerate() {
        let Ok((mut slot, mut t2, mut tf, mut tc, mut tr, mut vis)) = slots.get_mut(e) else { continue };
        match texts.get(i) {
            Some(c) => {
                let size = (c.size * scale).round().max(1.0);
                if slot.text != c.text {
                    slot.text = c.text.clone();
                    t2.0 = c.text.clone();
                }
                if slot.size != size {
                    slot.size = size;
                    tf.font_size = FontSize::Px(size);
                }
                if slot.col != c.col {
                    slot.col = c.col;
                    tc.0 = c.col;
                }
                let top = c.y * scale - BASELINE_EM * size;
                tr.translation = Vec3::new((c.x * scale - px.x * 0.5).round(), (px.y * 0.5 - top).round(), 1.0 + i as f32 * 0.001);
                if *vis != Visibility::Visible {
                    *vis = Visibility::Visible;
                }
            }
            None => {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }
}

#[cfg(test)]
mod place_tests {
    use super::*;

    #[test]
    fn a_tag_steps_off_the_boxes_and_the_other_tags() {
        let screen = Vec2::new(1600.0, 900.0);
        let r = |x: f32, y: f32, w: f32, h: f32| Rect::from_corners(Vec2::new(x, y), Vec2::new(x + w, y + h));
        let label = r(550.0, 11.0, 500.0, 34.0);
        let score = r(16.0, 10.0, 280.0, 38.0);
        let map = r(16.0, 400.0, 180.0, 470.0);
        let mut keep = vec![label, score, map];
        let free = |keep: &[Rect], at: Vec2, size: Vec2| {
            let t = Rect::from_corners(at, at + size);
            keep.iter().all(|k| k.intersect(t).is_empty()) && at.x >= 0.0 && at.y >= 0.0 && t.max.x <= screen.x && t.max.y <= screen.y
        };
        let size = Vec2::new(70.0, 25.0);
        assert_eq!(place_off(&keep, screen, Vec2::new(800.0, 400.0), size), Some(Vec2::new(800.0, 400.0)));
        for want in [Vec2::new(760.0, 14.0), Vec2::new(100.0, 5.0), Vec2::new(60.0, 600.0), Vec2::new(900.0, -30.0), Vec2::new(1580.0, 890.0)] {
            let at = place_off(&keep, screen, want, size).unwrap();
            assert!(free(&keep, at, size), "{want} -> {at}");
            assert!(at.distance(want.clamp(Vec2::ZERO, screen - size)) < 260.0, "{want} -> {at}: near where it was wanted");
            keep.push(Rect::from_corners(at, at + size));
        }
        let mut keep = vec![label];
        for _ in 0..10 {
            let at = place_off(&keep, screen, Vec2::new(780.0, 30.0), size).unwrap();
            assert!(free(&keep, at, size));
            keep.push(Rect::from_corners(at, at + size));
        }
    }
}
