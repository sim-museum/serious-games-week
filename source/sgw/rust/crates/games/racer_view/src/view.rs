// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bake::{self, Grade};
use crate::camera::{self, View};
use crate::cars::{self, CarModel};
use crate::frames::{self, SceneFrame};
use crate::input::{DeviceFrame, InputState, Key, Keys, PlayerInput};
use crate::live::{self, Drawn, HatGround, Rig, TraceSource, WorldSource, SIM_HZ};
use crate::meshbuild::Part;
use crate::track::{self, TrackScene};
use crate::trackmat::{Light, TrackArrayMaterial, TrackMaterial, TrackMaterialPlugin};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ClearColorConfig, Hdr, RenderTarget};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::GlobalAmbientLight;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

pub const VIEW_W: u32 = 1280;
pub const VIEW_H: u32 = 720;
pub const CELL: f32 = 400.0;
pub const MAIN_CELL: f32 = 1600.0;
fn cell() -> f32 { CELL }
pub const FOG_FAR: f32 = 2800.0;
pub const FOG_START: f32 = 1000.0;
pub const MIRROR_PX: u32 = 192;
pub const LAYER_OBJ: usize = 2;
pub const LAYER_OBJ_MIRROR: usize = 3;
pub const MIRROR_OBJ_REACH: f32 = 450.0;
pub const LAYER_TRACK: usize = 4;
pub const LAYER_TRACK_MIRROR: usize = 5;
pub const LAYER_SHADOW: usize = 6;
pub const LAYER_CAR: usize = 7;
pub const LAYER_CAR_MIRROR: usize = 8;
pub const LAYER_OWN_MIRROR: usize = 9;
pub const MIRROR_CAR_REACH: f32 = 150.0;
pub const MIRROR_TRACK_REACH: f32 = 1800.0;
pub const MIRROR_SLOW_S: f32 = 0.014;
pub const MIRROR_CROSSED: bool = false;
const LEVER_LIGHT: (f32, f32) = (0.95, 0.45);
pub const DASH_LIGHT: Option<(f32, f32)> = Some((1.2, 0.78));
pub const LOTUS_WHEEL_LIGHT: (f32, f32) = (1.2, 0.34);
pub const LOTUS_GLOVE_LIGHT: (f32, f32) = (1.6, 1.0);
pub const LOTUS_SLEEVE_LIGHT: (f32, f32) = (1.35, 0.85);
pub const LOTUS_MIRROR_LIGHT: (f32, f32) = (1.25, 0.75);
pub const TEAM_WHEEL_LIGHT: (f32, f32) = (1.2, 0.6);
pub const COCKPIT_MAXLAT: f32 = 0.30;
fn look_flank_on() -> bool { static F: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *F.get_or_init(|| std::env::var("RV_LOOK_FLANK").map_or(true, |v| v != "0")) }
fn cockpit_slice() -> bool { std::env::var("RV_COCKPIT_SLICE").map_or(true, |v| v != "0") }
pub const LUX: f32 = 3600.0;

#[derive(Clone, Debug)]
pub struct Shot { pub t: f64, pub view: View, pub name: String, pub look: camera::Look }

#[derive(Resource, Clone)]
pub struct Config {
    pub data_root: PathBuf,
    pub track: String,
    pub trace: PathBuf,
    pub shots: Vec<Shot>,
    pub out_dir: PathBuf,
    pub size: (u32, u32),
    pub objects: bool,
    pub fullscreen: bool,
    pub monitor: Option<usize>,
    pub live: bool,
    pub start: f64,
    pub hud_smoke: bool,
    pub no_interp: bool,
    pub car: String,
    pub nai: usize,
    pub cull: bool,
    pub show_fps: bool,
    pub mirror_detail: crate::mirrordetail::MirrorDetail,
    pub head: crate::headtrack::HeadCfg,
    pub msaa: u32,
    pub label: String,
    pub colour: Option<(u8, u8, u8)>,
}

pub fn parse_shots(s: &str) -> Result<Vec<Shot>, String> {
    let mut v = Vec::new();
    for (i, spec) in s.split(';').filter(|x| !x.trim().is_empty()).enumerate() {
        let f: Vec<&str> = spec.split(':').collect();
        let t: f64 = f[0].trim().parse().map_err(|_| format!("shot {i}: bad time '{}'", f[0]))?;
        let view = match f.get(1).map(|x| x.trim()) { Some("0") | Some("cockpit") => View::Cockpit, Some("tv") => View::Tv, Some("f10") => View::F10, Some("nose") => View::Nose, Some("rsusp") => View::Rsusp, _ => View::Chase };
        let look = match f.get(3).map(|x| x.trim()) {
            None | Some("") => camera::Look::default(),
            Some("left") => camera::Look::wanted(-1.0, false, view),
            Some("right") => camera::Look::wanted(1.0, false, view),
            Some("back") => camera::Look::wanted(0.0, true, view),
            Some(d) => camera::Look { yaw: d.parse().map_err(|_| format!("shot {i}: bad look '{d}' (left, right, back or degrees)"))?, back: false },
        };
        v.push(Shot { t, view, name: f.get(2).map(|x| x.trim().to_string()).unwrap_or_else(|| format!("shot{i}")), look });
    }
    Ok(v)
}

pub fn part_mesh(p: &Part) -> Mesh {
    let mut m = part_mesh_rank(p, 0);
    if !p.rank.is_empty() && p.rank.len() == p.pos.len() {
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, p.col.iter().zip(&p.rank).map(|(c, r)| [c[0], c[1], c[2], 2.0 + *r as f32 / 64.0]).collect::<Vec<[f32; 4]>>());
    }
    m
}

pub fn part_mesh_rank(p: &Part, rank: u32) -> Mesh {
    let alpha = 1.0 + rank as f32 / 64.0;
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, p.pos.clone());
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, p.nrm.clone());
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, p.uv.clone());
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, p.col.iter().map(|c| [c[0], c[1], c[2], alpha]).collect::<Vec<[f32; 4]>>());
    m
}

pub fn texture_image(t: &crate::mip::Rgba) -> Image {
    let (data, levels) = texture_mips(t);
    image_from_mips(t.w, t.h, 1, data, levels)
}

pub fn texture_mips(t: &crate::mip::Rgba) -> (Vec<u8>, u32) {
    let (mut w, mut h) = (t.w as usize, t.h as usize);
    let mut data = t.px.clone();
    let mut level = t.px.clone();
    let mut levels = 1u32;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                let mut acc = [0u32; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (sx, sy) = ((x * 2 + dx).min(w - 1), (y * 2 + dy).min(h - 1));
                    let i = 4 * (sy * w + sx);
                    for k in 0..4 { acc[k] += level[i + k] as u32; }
                }
                for k in 0..4 { next[4 * (y * nw + x) + k] = (acc[k] / 4) as u8; }
            }
        }
        data.extend_from_slice(&next);
        level = next; w = nw; h = nh; levels += 1;
    }
    (data, levels)
}

pub fn image_from_mips(w: u32, h: u32, layers: u32, data: Vec<u8>, levels: u32) -> Image {
    let mut img = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: layers }, TextureDimension::D2, vec![0; (w * h * 4 * layers) as usize], TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
    img.data = Some(data);
    img.texture_descriptor.mip_level_count = levels;
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, address_mode_w: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8, ..default()
    });
    img
}

pub fn clamp_to_edges(img: &mut Image, (u, v): (bool, bool)) {
    if let ImageSampler::Descriptor(d) = &mut img.sampler {
        if u { d.address_mode_u = ImageAddressMode::ClampToEdge; }
        if v { d.address_mode_v = ImageAddressMode::ClampToEdge; }
    }
}
pub fn uv_fits(lo: [f32; 2], hi: [f32; 2]) -> (bool, bool) { (lo[0] >= -0.01 && hi[0] <= 1.01, lo[1] >= -0.01 && hi[1] <= 1.01) }
pub fn seam_clamp_on() -> bool { std::env::var("RV_SEAM_CLAMP").map_or(true, |v| v != "0") }

fn lateral_split(part: &Part, cut: f32) -> (Part, Part) {
    let mut far = Part { tex: part.tex.clone(), ..Default::default() };
    let mut near = Part { tex: part.tex.clone(), ..Default::default() };
    for t in 0..part.pos.len() / 3 {
        let r = 3 * t..3 * t + 3;
        let wide = r.clone().any(|i| part.pos[i][2].abs() > cut);
        let dst = if wide { &mut far } else { &mut near };
        for i in r { dst.pos.push(part.pos[i]); dst.nrm.push(part.nrm[i]); dst.uv.push(part.uv[i]); dst.col.push(part.col[i]); }
    }
    (near, far)
}
fn has_cutout(t: &crate::mip::Rgba) -> bool { t.px.chunks_exact(4).any(|p| p[3] < 0x80) }

pub fn sky_mesh(g: &Grade) -> Mesh {
    let (rings, segs) = (32usize, 32usize);
    let r = 2800.0f32;
    let mut pos = Vec::new();
    let mut col = Vec::new();
    let mut ring_pts: Vec<Vec<([f32; 3], [f32; 4])>> = Vec::new();
    for i in 0..=rings {
        let el = std::f32::consts::FRAC_PI_2 - std::f32::consts::PI * i as f32 / rings as f32;
        let t = el.sin().max(0.0).powf(0.55);
        let c: Vec<f32> = (0..3).map(|k| bake::srgb_to_linear(g.horizon[k] + (g.zenith[k] - g.horizon[k]) * t)).collect();
        let mut row = Vec::new();
        for j in 0..=segs {
            let az = std::f32::consts::TAU * j as f32 / segs as f32;
            row.push(([r * el.cos() * az.cos(), r * el.sin(), r * el.cos() * az.sin()], [c[0], c[1], c[2], 1.0]));
        }
        ring_pts.push(row);
    }
    for i in 0..rings {
        for j in 0..segs {
            for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 0), (1, 1), (0, 1)] {
                let (p, c) = ring_pts[i + a][j + b];
                pos.push(p);
                col.push(c);
            }
        }
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    let n = pos.len();
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; n]);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 0.0]; n]);
    m
}

#[derive(Component)]
pub struct CarRoot(pub usize);
#[derive(Component)]
pub struct DriverPart;
#[derive(Component)]
pub struct BodyNode(pub usize);
#[derive(Clone, Copy)]
struct Needle { frame: crate::interior::DialFrame, kind: NeedleKind }
#[derive(Clone, Copy)]
enum NeedleKind { Tach, Tell, Dial(usize), TeamTach(f64, f64, f64, f64), TeamDial(usize) }
#[derive(Component)]
pub struct MainCam;

#[derive(Component, Clone, Copy, Debug)]
pub struct Backdrop { pub r: f32, pub one_sided: bool, pub x: f32, pub z: f32 }
fn backdrop_range(cam: Query<&Transform, With<MainCam>>, mut parts: Query<(&Backdrop, &mut Visibility)>) {
    let Ok(c) = cam.single() else { return };
    let e = c.translation;
    for (b, mut v) in parts.iter_mut() {
        let want = if (e.x - b.x).hypot(e.z - b.z) > b.r { Visibility::Hidden } else { Visibility::Inherited };
        if *v != want { *v = want; }
    }
}
fn direct_draws(mut commands: Commands, cams: Query<Entity, Added<Camera3d>>) {
    static INDIRECT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *INDIRECT.get_or_init(|| std::env::var("RV_INDIRECT").is_ok_and(|v| v == "1")) { return }
    for e in &cams { commands.entity(e).insert(bevy::render::view::NoIndirectDrawing); }
}
#[derive(Component)]
pub struct MirrorCam;

#[derive(Component, Clone, Copy, Debug)]
pub struct LapBin { pub bin: i32, pub object: bool, pub mirror: bool }

#[derive(Resource)]
struct LapState { lw: Option<racer_glue::lapwin::LapWin>, main: Option<racer_glue::lapwin::Win>, mirrors: Vec<racer_glue::lapwin::Win> }

#[derive(Resource)]
struct MirrorLevel { mode: crate::mirrordetail::MirrorDetail, auto: crate::mirrordetail::MirrorAuto, low: bool, slow: Option<(f64, f64, f64)> }

fn lap_window(mut st: ResMut<LapState>, level: Res<MirrorLevel>, main: Query<&Transform, With<MainCam>>, mirrors: Query<&Transform, With<MirrorCam>>, mut parts: Query<(&LapBin, &mut Visibility)>) {
    let st = &mut *st;
    let Some(lw) = st.lw.as_mut() else { return };
    let Ok(m) = main.single() else { return };
    let win = |lw: &mut racer_glue::lapwin::LapWin, key: u8, g: &Transform| {
        let e = g.translation; let f = g.forward().as_vec3();
        let (c, _) = lw.line.near_d(e.x as f64, -(e.z as f64));
        lw.view(key, c, [f.x as f64, f.y as f64, f.z as f64])
    };
    let mw = win(lw, 0, m);
    let mirs: Vec<racer_glue::lapwin::Win> = mirrors.iter().enumerate().map(|(i, g)| win(lw, 1 + i as u8, g)).collect();
    if std::env::var_os("RV_LAPWIN_LOG").is_some() { let e = m.translation; eprintln!("lapwin: main eye ({:.0}, {:.0}, {:.0}) c {:.0} behind {:.0} ahead {:.0}; {} mirrors {:?}", e.x, e.y, e.z, mw.c, mw.behind, mw.ahead, mirs.len(), mirs.iter().map(|w| (w.c.round(), w.behind.round(), w.ahead.round())).collect::<Vec<_>>()); }
    st.main = Some(mw); st.mirrors = mirs;
    let low_objs: Vec<racer_glue::lapwin::Win> = if level.low { st.mirrors.iter().map(|w| { let mut w = w.clone(); w.behind = w.behind.min(crate::mirrordetail::LOW_OBJ_REACH); w.ahead = w.ahead.min(crate::mirrordetail::LOW_OBJ_REACH); w }).collect() } else { Vec::new() };
    let lw = st.lw.as_ref().unwrap();
    let mut known: HashMap<(i32, bool, bool), bool> = HashMap::new();
    for (b, mut v) in parts.iter_mut() {
        let show = *known.entry((b.bin, b.object, b.mirror)).or_insert_with(|| {
            let inside = |w: &racer_glue::lapwin::Win| if b.object { lw.object_key_in(w, b.bin) } else { lw.track_key_in(w, b.bin) };
            if b.mirror { let wins = if level.low && b.object { &low_objs } else { &st.mirrors }; wins.is_empty() || wins.iter().any(inside) } else { inside(&mw) }
        });
        let want = if show { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want { *v = want; }
    }
}
#[derive(Component)]
pub struct SkyDome;
#[derive(Component)]
pub struct HorizonRing(pub f32);
#[derive(Resource)]
struct HudLayer { canvas: crate::hud::Canvas, font: crate::hud::Font, image: Handle<Image>, smoke: bool, drivers: Vec<String>, last: Option<crate::hud::Hud>, band: Option<crate::band::BandState>, banner: crate::sections::Banner, fps: crate::hud::FpsMeter, gpu: crate::gpuwarn::GpuWatch, label: String, label_rgb: Option<crate::hud::Rgb>, you: String }

pub struct Loaded {
    pub cfg: Config,
    pub scene: TrackScene,
    pub baked: Vec<Part>,
    pub baked_main: Vec<Part>,
    pub baked_bins: Vec<i32>,
    pub baked_main_bins: Vec<i32>,
    pub models: Vec<CarModel>,
    pub entrants: cars::Entrants,
    pub cockpit: Option<CarModel>,
    pub team: Option<crate::teamcockpit::Team>,
    pub trace: Vec<racer_sim::trace::Frame>,
    pub ground: Option<HatGround>,
    pub pose_ix: Vec<usize>,
    pub all_cockpits: bool,
    pub helmets: Vec<crate::helmets::HelmetSrc>,
}

#[derive(Resource)]
struct Data(Rc<Loaded>);

#[derive(Resource)]
struct Skid { layer: crate::skid::SkidLayer, mat: Handle<StandardMaterial>, cells: std::collections::HashMap<(i32, i32), (Entity, Handle<Mesh>)>, generation: u32, upto: Option<usize> }

fn lay_marks(layer: &mut crate::skid::SkidLayer, sf: &SceneFrame, ground: Option<&HatGround>) {
    let g = ground.map(|g| g as &dyn live::Ground);
    let slide = <[f64; 4]>::try_from(sf.slide.as_slice()).ok();
    layer.feed_car_slide(0, (sf.you.x, sf.you.y, sf.you.z, sf.you.theta), sf.t, slide, g);
    for (k, p) in sf.ai.iter().enumerate() { layer.feed_car(k + 1, (p.x, p.y, p.z, p.theta), sf.t, g); }
}

fn skid_upload(mut skid: ResMut<Skid>, mut meshes: ResMut<Assets<Mesh>>, mut commands: Commands) {
    if !skid.layer.dirty { return; }
    skid.layer.dirty = false;
    let sk = &mut *skid;
    if sk.generation != sk.layer.generation {
        for (_, (e, _)) in sk.cells.drain() { commands.entity(e).despawn(); }
        sk.generation = sk.layer.generation;
    }
    for (key, cell) in sk.layer.cells.iter_mut() {
        if !cell.dirty { continue; }
        cell.dirty = false;
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in &cell.pos { let p = Vec3::from(*p); lo = lo.min(p); hi = hi.max(p); }
        let aabb = bevy::camera::primitives::Aabb::from_min_max(lo, hi);
        if let Some((e, h)) = sk.cells.get(key) {
            if let Some(mut m) = meshes.get_mut(h) {
                m.insert_attribute(Mesh::ATTRIBUTE_POSITION, cell.pos.clone());
                m.insert_attribute(Mesh::ATTRIBUTE_COLOR, cell.col.clone());
            }
            commands.entity(*e).insert(aabb);
        } else {
            let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
            m.insert_attribute(Mesh::ATTRIBUTE_POSITION, cell.pos.clone());
            m.insert_attribute(Mesh::ATTRIBUTE_COLOR, cell.col.clone());
            let h = meshes.add(m);
            let e = commands.spawn((Mesh3d(h.clone()), MeshMaterial3d(sk.mat.clone()), Transform::default(), aabb)).id();
            sk.cells.insert(*key, (e, h));
        }
    }
}
unsafe impl Send for Data {}
unsafe impl Sync for Data {}

#[derive(Resource)]
struct Target(Handle<Image>);

fn part_bounds(part: &Part) -> (Vec3, Vec3, f32) {
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in &part.pos { for k in 0..3 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); } }
    let hd = if part.pos.is_empty() { 0.0 } else { 0.5 * ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2) + (hi[2] - lo[2]).powi(2)).sqrt() };
    (Vec3::from(lo), Vec3::from(hi), hd)
}

fn range(far: f32) -> bevy::camera::visibility::VisibilityRange {
    bevy::camera::visibility::VisibilityRange { use_aabb: true, ..bevy::camera::visibility::VisibilityRange::abrupt(0.0, far) }
}

#[derive(Resource, Default)]
struct MirrorSpecs(Vec<(Handle<Mesh>, Handle<TrackMaterial>, usize, Option<f32>, Option<LapBin>, Option<bevy::camera::primitives::Aabb>)>);
#[derive(Resource, Default)]
struct MirrorArr(Vec<(Handle<Mesh>, Handle<TrackArrayMaterial>, usize, Option<f32>, Option<LapBin>)>);
#[derive(Resource, Default)]
struct WantMirror(bool);

fn mirror_copies(want: Res<WantMirror>, specs: Res<MirrorSpecs>, arr: Res<MirrorArr>, mut commands: Commands, mut root: Local<Option<Entity>>) {
    match (want.0, *root) {
        (true, None) => {
            let r = commands.spawn((Transform::default(), Visibility::default())).id();
            for (mesh, mat, layer, reach, lap, full_box) in &specs.0 {
                let mut e = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Transform::default(), RenderLayers::layer(*layer)));
                if let Some(r) = reach { e.insert(range(*r)); }
                if let Some(l) = lap { e.insert(*l); }
                if let Some(a) = full_box { e.insert((*a, bevy::camera::visibility::NoAutoAabb)); }
                let id = e.id();
                commands.entity(r).add_child(id);
            }
            for (mesh, mat, layer, reach, lap) in &arr.0 {
                let mut e = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Transform::default(), RenderLayers::layer(*layer), bevy::render::batching::NoAutomaticBatching));
                if let Some(r) = reach { e.insert(range(*r)); }
                if let Some(l) = lap { e.insert(*l); }
                let id = e.id();
                commands.entity(r).add_child(id);
            }
            *root = Some(r);
        }
        (false, Some(r)) => { commands.entity(r).despawn(); *root = None; }
        _ => {}
    }
}

#[derive(Resource, Default)]
struct HelmetMats { mats: Vec<(usize, Handle<TrackMaterial>)>, shown: Vec<Option<crate::helmets::Rgb>> }

fn helmet_src(d: &Loaded, k: usize) -> crate::helmets::HelmetSrc { d.helmets.get(k).copied().unwrap_or_else(|| crate::helmets::default_src(k)) }

fn helmet_colours(live: Option<NonSend<LiveSession>>, data: Res<Data>, hm: Option<ResMut<HelmetMats>>, mut tmats: ResMut<Assets<TrackMaterial>>) {
    let Some(mut hm) = hm else { return };
    if hm.mats.is_empty() { return; }
    let d = &data.0;
    let people = live.as_ref().and_then(|l| l.frame.as_ref()).and_then(|f| f.0.hud.people.as_ref());
    let n = d.models.len();
    if hm.shown.len() != n { hm.shown = vec![None; n]; }
    let want: Vec<crate::helmets::Rgb> = (0..n).map(|k| crate::helmets::colour(helmet_src(d, k), d.cfg.colour, people)).collect();
    let HelmetMats { mats, shown } = &mut *hm;
    for (k, h) in mats.iter() {
        if shown[*k] == Some(want[*k]) { continue; }
        if let Some(mut m) = tmats.get_mut(h) { m.set_helmet(want[*k]); }
    }
    for k in 0..n { shown[k] = Some(want[k]); }
}

#[derive(Resource, Default)]
struct Rigging { far_body: Vec<(usize, Entity)>, roots: Vec<Entity>, bodies: Vec<Entity>, wheels: Vec<(Entity, usize, bool, Vec3, usize)>, drivers: Vec<(usize, Entity)>, cam: Option<Entity>, hud: Option<Entity>, mirror_cams: Vec<(Entity, f32)>, shadow_cam: Option<Entity>, shadow_info: Option<Handle<Image>>, car_parts: Vec<(usize, Entity)>, pose_ix: Vec<usize>,
    pits: Vec<Pit>, pit_of: Vec<Option<usize>>,
    own_tail: Vec<Entity>,
    body_hide: Vec<(usize, Entity)>,
    driver_figs: Vec<(usize, Entity)>,
    flank: Vec<(usize, Entity)> }

struct Pit { root: Entity, local: Transform, levers: Vec<(Entity, crate::interior::Shifter)>, team_dials: Vec<(&'static str, Vec<(f64, f64)>)>, steer_node: Option<(Entity, Vec3)>,
    needles: Vec<(Entity, Needle)>, sleeves: Vec<(Entity, crate::sleeve::Sleeve)>, hands: Vec<(Entity, Part, usize)>, sw_center: Vec3, lamps: Vec<(Entity, u8)>,
    seat: Vec3, view: crate::camera::Viewpoint }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PitKind { Lotus, Team, StandIn }

pub fn viewed_slot(pose_ix: &[usize], ncar: usize, focus: usize) -> usize {
    if focus == 0 { return 0; }
    (1..ncar).find(|&k| pose_ix.get(k).copied().unwrap_or(k - 1) == focus - 1).unwrap_or(0)
}

pub fn plan_pits(names: &[&str], own: Option<PitKind>, all: bool, mut kind_of: impl FnMut(usize) -> PitKind) -> (Vec<(PitKind, usize)>, Vec<Option<usize>>) {
    let mut plan: Vec<(PitKind, usize)> = Vec::new();
    let mut pit_of = vec![None; names.len()];
    if names.is_empty() { return (plan, pit_of); }
    if let Some(k0) = own { plan.push((k0, 0)); pit_of[0] = Some(0); }
    if !all { return (plan, pit_of); }
    for k in 1..names.len() {
        if let Some(j) = (0..k).find(|&j| names[j] == names[k] && pit_of[j].is_some()) { pit_of[k] = pit_of[j]; continue; }
        plan.push((kind_of(k), k));
        pit_of[k] = Some(plan.len() - 1);
    }
    (plan, pit_of)
}

#[derive(Resource, Default)]
struct ShotState { cur: Option<(usize, SceneFrame, Drawn)>, idx: usize, frames: u32, requested: bool, wait: u32, stats: Vec<String>, started: Option<std::time::Instant>, frame_ms: Vec<f64> }

#[derive(Resource, Clone, Copy, Debug)]
pub struct BandView { pub bh: u32, pub w: u32, pub h: u32, pub shown: bool }

impl BandView {
    pub fn new(w: u32, h: u32) -> BandView {
        let on = crate::hud::band_on() && std::env::var("RV_BAND_VIEWPORT").map_or(true, |v| v != "0");
        BandView { bh: if on { band_height(h) } else { 0 }, w, h, shown: true }
    }
    pub fn view(&self, fov_y: f32) -> (f32, Option<(u32, u32)>) { self.view_ref(fov_y, crate::gfx::WIDE) }
    pub fn view_ref(&self, fov_y: f32, wide: f32) -> (f32, Option<(u32, u32)>) {
        let (w, h) = (self.w as f32, self.h.max(1) as f32);
        if self.bh == 0 { return (crate::gfx::view_fov_y_ref(fov_y, w / h, wide), None); }
        let h3 = (self.h - self.bh).max(1);
        let base = crate::gfx::view_fov_y_ref(fov_y, w / h3 as f32, wide);
        if self.shown { (base, Some((self.bh, h3))) } else { (2.0 * ((base / 2.0).tan() * h / h3 as f32).atan(), None) }
    }
}

pub fn band_height(h: u32) -> u32 { ((0.27 * h as f64).round().clamp(150.0, 0.45 * h as f64)) as u32 }

pub fn load(cfg: Config) -> Result<Loaded, String> {
    let t0 = std::time::Instant::now();
    let scene = track::load_track(&cfg.data_root, &cfg.track, cfg.objects)?;
    eprintln!("racer_view: {}", scene.stats);
    let g = bake::grade(&cfg.track);
    let lap = scene.lap.as_ref().filter(|_| cfg.cull);
    let (baked, baked_main, baked_bins, baked_main_bins) = if cfg.cull {
        let (st, tags) = bake::bake_static_tagged(&scene, &g);
        let main_cell = std::env::var("RV_CELL").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(MAIN_CELL);
        if main_cell > CELL {
            let (a, ab) = bake::chunk_lap(st.clone(), &tags, CELL, lap);
            let (m, mb) = bake::chunk_lap(st, &tags, main_cell, lap);
            (a, m, ab, mb)
        } else { let (a, ab) = bake::chunk_lap(st, &tags, CELL, lap); (a, Vec::new(), ab, Vec::new()) }
    } else { (bake::bake_static(&scene, &g), Vec::new(), Vec::new(), Vec::new()) };
    eprintln!("racer_view: main-camera cells: {} parts", baked_main.len());
    eprintln!("racer_view: baked {} parts, {} triangles ({:.1} s)", baked.len(), baked.iter().map(|p| p.pos.len() / 3).sum::<usize>(), t0.elapsed().as_secs_f32());
    let cache = cars::cache_dir();
    let mut models = Vec::new();
    crate::hud::set_rev_scale(racer_launcher::engine::Curves::load().k_r(&cfg.car));
    let entrants = cars::entrants_in(&cfg.data_root, &cache, &cfg.car, cfg.nai)?;
    crate::hud::set_lamp_at(entrants.you.view.and_then(|v| std::path::Path::new(v).file_name().map(|n| n.to_string_lossy().to_lowercase()))
        .map_or((45.0, 0.51), |n| crate::band::lamp_at(n.split('-').next().unwrap_or(""))));
    for spec in std::iter::once(&entrants.you).chain(entrants.field.iter()) {
        match cars::load_car(&cfg.data_root, &cache, spec) {
            Ok(m) => { eprintln!("racer_view: car {}: {} triangles", m.name, m.body.iter().map(|p| p.pos.len() / 3).sum::<usize>()); models.push(m); }
            Err(e) => return Err(format!("car {}: {e}", spec.name)),
        }
    }
    let cockpit = if entrants.you.lotus { None } else { Some(cars::load_car(&cfg.data_root, &cache, &cars::YOU).map_err(|e| format!("cockpit: {e}"))?) };
    let trace = if cfg.trace.as_os_str().is_empty() { Vec::new() } else { racer_sim::trace::read(&cfg.trace)? };
    eprintln!("racer_view: trace {} frames; total load {:.1} s", trace.len(), t0.elapsed().as_secs_f32());
    let ground = HatGround::from_parts(if crate::skidpad::is_skidpad(&cfg.track) { &scene.main[..1] } else { &scene.main[..] }).map_err(|e| eprintln!("racer_view: no ground ({e}); the body follows the physics tilt")).ok();
    let team = match &cockpit {
        Some(lot) if std::env::var_os("RV_LOTUS_COCKPIT").is_none() => team_for(&cfg.data_root, &cache, &entrants.you, models.first(), lot),
        _ => None,
    };
    crate::camera::set_viewpoint(team.as_ref().map_or_else(|| crate::teamcockpit::viewpoint("Lotus"), |t| t.view));
    crate::camera::set_seat(team.as_ref().map_or(Vec3::ZERO, |t| t.seat));
    Ok(Loaded { cfg, scene, baked, baked_main, baked_bins, baked_main_bins, models, entrants, cockpit, team, trace, ground, pose_ix: Vec::new(), all_cockpits: false, helmets: Vec::new() })
}

pub fn team_for(data_root: &std::path::Path, cache: &std::path::Path, spec: &cars::CarSpec, model: Option<&cars::CarModel>, lot: &cars::CarModel) -> Option<crate::teamcockpit::Team> {
    let lint = lot.interior.as_ref()?;
    let lv = racer_data::carset::folder_view(&data_root.join("cars").join("cars67/lotus"), cache).ok()?;
    let (tv, file) = match (spec.view, spec.folder.strip_prefix("1967-X/")) {
        (_, Some(tail)) => (racer_data::carset::folder_view(&data_root.join("cars").join(spec.folder), cache).ok()?, format!("{tail}d.3do")),
        (Some(v), None) => {
            let off = model.map(|m| m.body_off).unwrap_or([-0.55, 0.30, 0.0]);
            return match crate::teamcockpit::load55(std::path::Path::new(v), spec.name, lint, &lv, [off[0], off[1]]) {
                Ok(t) => Some(t),
                Err(e) => { eprintln!("racer_view: team cockpit {}: {e}; the Lotus' stands in", spec.name); None }
            };
        }
        _ => return None,
    };
    match crate::teamcockpit::load(&tv, &file, spec.name, lint, &lv, spec.name, None) {
        Ok(t) => Some(t),
        Err(e) => { eprintln!("racer_view: team cockpit {}: {e}; the Lotus' stands in", spec.name); None }
    }
}

pub fn window_for(cfg: &Config) -> Window {
    window_for_tile(cfg, seat_tile())
}

pub fn seat_tile() -> Option<iq_sgwplay::windows_here::Tile> {
    match iq_sgwplay::windows_here::start(iq_sgwplay::windows_here::Tile::from_env()) {
        iq_sgwplay::windows_here::Start::Window(t) => Some(t),
        iq_sgwplay::windows_here::Start::GameDefault => None,
    }
}

pub fn window_for_tile(cfg: &Config, tile: Option<iq_sgwplay::windows_here::Tile>) -> Window {
    Window { title: if cfg.label.trim().is_empty() { "Sim Racing".into() } else { cfg.label.trim().to_string() }, resolution: (cfg.size.0, cfg.size.1).into(),
        mode: if tile.is_some() || (cfg.monitor.is_some() && seat_late_fullscreen()) { bevy::window::WindowMode::Windowed } else { window_mode(cfg.fullscreen, cfg.monitor) },
        present_mode: if crate::gfx::no_vsync() { bevy::window::PresentMode::AutoNoVsync } else { default() },
        visible: cfg.monitor.is_none(),
        name: Some(iq_common::about::APP_ID.into()), ..default() }
}

fn seat_late_fullscreen() -> bool { std::env::var("RACER_SEAT_LATE_FULLSCREEN").is_ok_and(|v| v == "1") }

pub fn window_mode(fullscreen: bool, monitor: Option<usize>) -> bevy::window::WindowMode {
    use bevy::window::{MonitorSelection, WindowMode};
    match (monitor, fullscreen) {
        (Some(n), _) => WindowMode::BorderlessFullscreen(MonitorSelection::Index(n)),
        (None, true) => WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
        (None, false) => WindowMode::Windowed,
    }
}

pub fn seat_monitor(lobby: &[iq_sgwplay::screens::Monitor], screen: usize, cands: &[(String, i32, i32)]) -> Option<usize> {
    iq_sgwplay::screens::pick(lobby, screen, cands)
}

#[derive(Resource)]
struct SeatMonitor(Option<usize>);

#[derive(Resource)]
struct SeatTile(Option<iq_sgwplay::windows_here::Tile>);

pub fn seat_window_rect(tile: iq_sgwplay::windows_here::Tile, pos: (i32, i32), size: (u32, u32)) -> (i32, i32, u32, u32) {
    tile.rect((pos.0, pos.1, size.0, size.1))
}

const SEAT_SHOW_TIMEOUT: f32 = 3.0;

fn place_on_seat_monitor(seat: Res<SeatMonitor>, tile: Res<SeatTile>, time: Res<Time<Real>>, monitors: Query<(Entity, &bevy::window::Monitor)>, mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>, mut done: Local<bool>) {
    let Some(n) = seat.0 else { return };
    if *done { return; }
    let late = seat_late_fullscreen();
    if late && time.elapsed_secs() < 2.0 { return; }
    if monitors.is_empty() {
        if time.elapsed_secs() > SEAT_SHOW_TIMEOUT {
            *done = true;
            if let Ok(mut w) = windows.single_mut() { w.visible = true; }
            eprintln!("racer: seat monitor {n}: no monitors listed, window shown anyway");
        }
        return;
    }
    *done = true;
    let list: Vec<(Entity, &bevy::window::Monitor)> = monitors.iter().collect();
    let cands: Vec<(String, i32, i32)> = list.iter().map(|(_, m)| (m.name.clone().unwrap_or_default(), m.physical_position.x, m.physical_position.y)).collect();
    let pick = seat_monitor(&iq_sgwplay::screens::monitors(), n, &cands);
    if let Ok(mut w) = windows.single_mut() {
        if let Some(t) = tile.0 {
            let m = list[pick.unwrap_or(0)].1;
            let (x, y, ww, hh) = seat_window_rect(t, (m.physical_position.x, m.physical_position.y), (m.physical_width, m.physical_height));
            w.mode = bevy::window::WindowMode::Windowed;
            w.resolution.set_physical_resolution(ww, hh);
            w.position = bevy::window::WindowPosition::At(IVec2::new(x, y));
            eprintln!("racer: seat monitor {n}: a window {ww}x{hh} at {x},{y} (one of {} players' windows here)", t.windows);
        } else if let Some(i) = pick {
            w.mode = bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Entity(list[i].0));
        } else if late {
            w.mode = window_mode(true, Some(n));
        }
        w.visible = true;
    }
    if let Some(i) = pick { eprintln!("racer: seat monitor {n}: {} at {},{}", cands[i].0, cands[i].1, cands[i].2); }
}

fn report_seat_output(seat: Res<SeatMonitor>, time: Res<Time<Real>>, windows: Query<(Entity, &Window), With<bevy::window::PrimaryWindow>>, mut tries: Local<u32>, _main: bevy::ecs::system::NonSendMarker) {
    let Some(n) = seat.0 else { return };
    if *tries > 5 || time.elapsed_secs() < SEAT_SHOW_TIMEOUT + 1.0 + *tries as f32 { return; }
    *tries += 1;
    let Ok((e, w)) = windows.single() else { return };
    if !w.visible { return; }
    let seen = bevy::winit::WINIT_WINDOWS.with_borrow(|ww| ww.get_window(e).map(|win| {
        let size = win.inner_size();
        (win.current_monitor().and_then(|m| m.name()), size.width, size.height)
    }));
    match seen {
        Some((Some(name), sw, sh)) => { eprintln!("racer: the window for monitor {n} is on output {name}, {sw}x{sh}"); *tries = 99; }
        Some((None, sw, sh)) if *tries > 5 => eprintln!("racer: the window for monitor {n}, {sw}x{sh}: the window system names no output"),
        _ => {}
    }
}

pub fn run(loaded: Loaded) { run_with(loaded, None, None) }

pub fn run_with(loaded: Loaded, injected: Option<Box<dyn WorldSource>>, injected_input: Option<InputState>) { run_seat(loaded, injected, injected_input, None) }

pub fn run_seat(loaded: Loaded, injected: Option<Box<dyn WorldSource>>, injected_input: Option<InputState>, chosen: Option<Option<crate::joydev::JoyDev>>) {
    let mut loaded = loaded;
    loaded.all_cockpits = injected.as_ref().is_some_and(|s| s.replays());
    let lap_state = loaded.scene.lap.clone().filter(|_| loaded.cfg.cull);
    let cfg = loaded.cfg.clone();
    let loaded_trace_clone = loaded.trace.clone();
    let mut app = App::new();
    let shot_mode = !cfg.shots.is_empty();
    let window = if shot_mode {
        WindowPlugin { primary_window: None, exit_condition: bevy::window::ExitCondition::DontExit, ..default() }
    } else {
        WindowPlugin { primary_window: Some(window_for(&cfg)), ..default() }
    };
    let diag = crate::gfx::GpuDiag::from_env();
    let render = bevy::render::RenderPlugin { synchronous_pipeline_compilation: diag.is_some(), ..default() };
    app.add_plugins(DefaultPlugins.set(window).set(render))
        .add_plugins(TrackMaterialPlugin)
        .insert_resource(Data(Rc::new(loaded)))
        .insert_resource(ShotState::default())
        .insert_resource(WantMirror::default())
        .insert_resource(crate::headtrack::HeadTrack::new(cfg.head))
        .add_systems(Update, mirror_copies.after(follow_sky))
        .add_systems(PostUpdate, crate::sprites::face_eye.after(bevy::transform::TransformSystems::Propagate))
        .add_systems(Update, direct_draws)
        .add_systems(Update, helmet_colours)
        .insert_resource(LapState { lw: lap_state, main: None, mirrors: Vec::new() })
        .insert_resource(bevy::winit::WinitSettings { focused_mode: bevy::winit::UpdateMode::reactive_low_power(std::time::Duration::from_micros(500)), unfocused_mode: bevy::winit::UpdateMode::reactive_low_power(std::time::Duration::from_micros(500)) })
        .add_systems(Startup, setup)
        .insert_resource(SeatMonitor(cfg.monitor))
        .insert_resource(SeatTile(seat_tile()))
        .add_systems(Update, (place_on_seat_monitor, report_seat_output))
        .insert_resource(MirrorLevel { mode: cfg.mirror_detail, auto: crate::mirrordetail::MirrorAuto::new(), low: cfg.mirror_detail == crate::mirrordetail::MirrorDetail::Low, slow: slow_frame_hook() })
        .add_systems(Update, (skid_upload, fit_window_blit, window_shot, window_frame_time, draw_stat, fps_update, mirror_level, report_msaa));
    app.insert_resource(GpuWatchOn(!shot_mode)).add_systems(Update, gpu_watch.after(fps_update));
    if cfg.live {
        let source: Box<dyn WorldSource> = match injected {
            Some(s) => s,
            None => match TraceSource::from_time(loaded_trace_clone, cfg.start) { Ok(s) => Box::new(s), Err(e) => { eprintln!("racer_view: {e}"); return } },
        };
        let preferred = injected_input.as_ref().map(|i| i.device.clone()).unwrap_or_default();
        let joy = if shot_mode { None } else { match chosen { Some(j) => j, None => crate::joydev::JoyDev::pick(std::path::Path::new("/dev/input"), &preferred) } };
        let input = injected_input.unwrap_or_else(|| InputState::new(racer_launcher::calib::JoyMap::default(), None, joy.is_none()));
        app.insert_non_send(LiveSession { hot_prev: [false; 5], band_on: true, map_zoom: 0, hold: false, source, rig: Rig::new(), input, keys: Keys::default(), joy, view: if !shot_mode && std::env::var("RACER_START_VIEW").is_ok_and(|s| s == "cockpit") { View::Cockpit } else { View::Chase }, race_view: None, frame: None, prev: None, interpolate: !shot_mode && !cfg.no_interp, paused: false, ticks: 0, started: None, last_input: PlayerInput::default(), damage_hold: (0.0, f64::NEG_INFINITY), flags: crate::flags::FlagTracker::new(), stalls: Vec::new() })
            .insert_resource(Time::<Fixed>::from_hz(SIM_HZ))
            .add_systems(FixedUpdate, live_tick)
            .add_systems(Update, band_visibility)
            .add_systems(Update, (present_live, shots.after(present_live), resume_live.after(shots)))
            .add_systems(Update, pit_stalls.before(shots));
        if !shot_mode { app.add_systems(Update, (esc_ends_race, input_at_window_shot)); }
    } else {
        app.add_systems(Update, shots);
    }
    app.add_systems(Update, (lap_window.after(shots), backdrop_range.after(shots), follow_sky.after(shots)));
    if let Some(d) = diag { app.add_plugins((bevy::render::diagnostic::RenderDiagnosticsPlugin, bevy::render::diagnostic::MeshAllocatorDiagnosticPlugin)).insert_resource(d).add_systems(Update, crate::gfx::gpu_diag); }
    app.add_systems(Update, head_update.before(present_live).before(shots));
    if !shot_mode { app.add_systems(Update, (f11_full_screen, start_note_window)); }
    app.run();
}

fn start_note_window(windows: Query<&Window, With<bevy::window::PrimaryWindow>>, mut frames: Local<u32>) {
    if racer_launcher::startnote::window_is_up() { return; }
    if windows.single().is_ok_and(|w| w.visible) {
        *frames += 1;
        if *frames >= 3 { racer_launcher::startnote::window_up(); }
    }
}

fn setup(mut commands: Commands, data: Res<Data>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, mut tmats: ResMut<Assets<TrackMaterial>>, mut amats: ResMut<Assets<TrackArrayMaterial>>, mut images: ResMut<Assets<Image>>,
         adapter: Option<Res<bevy::render::renderer::RenderAdapter>>, device: Option<Res<bevy::render::renderer::RenderDevice>>) {
    let d = &data.0;
    let g = bake::grade(&d.cfg.track);
    for _ in 0..std::env::var("RV_MATPAD").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0) { let _ = tmats.add(TrackMaterial::new_car(&g, (1.0, 0.75), 0.0, None, false)); }
    let mut img_cache: HashMap<String, (Handle<Image>, bool)> = HashMap::new();
    let (mut ntex, mut nmiss) = (0, 0);
    let shadow = crate::shadow::ShadowHandles { map: images.add(crate::shadow::new_map()), info: images.add(crate::shadow::new_info()) };
    let mut mat_cache: HashMap<String, Handle<TrackMaterial>> = HashMap::new();
    let mut mirror_specs = MirrorSpecs::default();
    let coarse = !d.baked_main.is_empty();
    let arr_on = std::env::var("RV_TEXARRAY").map_or(true, |v| v != "0");
    let arr_nomerge = std::env::var("RV_TEXARRAY").map_or(false, |v| v == "2");
    struct ArrTex { w: u32, h: u32, levels: u32, cutout: bool, foliage: bool, veg: bool, mips: Vec<u8>, clamp: (bool, bool) }
    struct ArrGroup { mat: TrackMaterial, w: u32, h: u32, levels: u32, names: Vec<String>, layer_of: HashMap<String, u32>, clamp: (bool, bool) }
    struct ArrMerged { is_main: bool, is_fine: bool, object: bool, bin: i32, group: usize, part: Part, uvb: Vec<[f32; 2]>, cull: Vec<[f32; 4]>, parts: Vec<(bevy::math::Vec3A, f32)> }
    let mut arr_tex: HashMap<String, Option<ArrTex>> = HashMap::new();
    let mut arr_groups: Vec<ArrGroup> = Vec::new();
    let mut arr_by_key: HashMap<String, usize> = HashMap::new();
    let mut arr_assign: HashMap<String, (usize, u32)> = HashMap::new();
    let mut arr_at: HashMap<(bool, bool, bool, i32, i32, i32, usize), usize> = HashMap::new();
    let mut arr_merged: Vec<ArrMerged> = Vec::new();
    let main_cell = std::env::var("RV_CELL").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(MAIN_CELL);
    let all_parts = d.baked_main.iter().enumerate().map(|(i, p)| (true, p, d.baked_main_bins.get(i).copied().unwrap_or(-1)))
        .chain(d.baked.iter().enumerate().map(|(i, p)| (!coarse, p, d.baked_bins.get(i).copied().unwrap_or(-1))));
    let hide_tex: Vec<String> = std::env::var("RV_HIDE_TRACKTEX").ok().map(|v| v.split(',').map(str::to_string).collect()).unwrap_or_default();
    if std::env::var_os("RV_LISTTEX").is_some() { let mut m: std::collections::BTreeMap<&str, usize> = Default::default(); for p in &d.baked { *m.entry(p.tex.as_str()).or_default() += p.pos.len() / 3; } eprintln!("racer_view: textures {m:?}"); }
    let ring_track = bake::track_key(&d.cfg.track) == "nurburgring" && std::env::var_os("RV_BACKDROP_TRACK").is_none();
    let mut uv_range: HashMap<String, ([f32; 2], [f32; 2])> = HashMap::new();
    for p in d.baked_main.iter().chain(d.baked.iter()) {
        let tn = p.tex.strip_suffix(bake::OBJ_SUFFIX).or_else(|| p.tex.strip_suffix(bake::SEC_SUFFIX)).unwrap_or(&p.tex);
        let tn = tn.split_once('\u{1}').map_or(tn, |x| x.0);
        let e = uv_range.entry(tn.to_string()).or_insert(([f32::MAX; 2], [f32::MIN; 2]));
        for uv in &p.uv { for k in 0..2 { e.0[k] = e.0[k].min(uv[k]); e.1[k] = e.1[k].max(uv[k]); } }
    }
    if std::env::var_os("RV_LISTTEX").is_some() { let mut v: Vec<_> = uv_range.iter().collect(); v.sort_by(|a, b| a.0.cmp(b.0)); for (t, r) in v { eprintln!("racer_view: uv {t} u {:.2}..{:.2} v {:.2}..{:.2}", r.0[0], r.1[0], r.0[1], r.1[1]); } }
    let clamp_of = |tn: &str, cutout: bool| if cutout && seam_clamp_on() { uv_range.get(tn).map_or((false, false), |r| uv_fits(r.0, r.1)) } else { (false, false) };
    for (is_main, p, bin) in all_parts {
        if p.pos.is_empty() || (!hide_tex.is_empty() && hide_tex.iter().any(|h| !h.is_empty() && p.tex.starts_with(h.as_str()))) { continue; }
        let is_fine = !is_main || !coarse;
        let object = p.tex.ends_with(bake::OBJ_SUFFIX);
        let is_sec = p.tex.ends_with(bake::SEC_SUFFIX);
        let texname = p.tex.strip_suffix(bake::OBJ_SUFFIX).or_else(|| p.tex.strip_suffix(bake::SEC_SUFFIX)).unwrap_or(&p.tex);
        let (texname, backdrop) = match texname.split_once('\u{1}') {
            Some((t, tag)) => { let f: Vec<f32> = tag.split(':').filter_map(|x| x.parse().ok()).collect(); (t, (f.len() == 4).then(|| Backdrop { r: f[0], one_sided: f[1] > 0.5, x: f[2], z: f[3] })) }
            None => (texname, None),
        };
        if !object && ring_track && { let lt = texname.to_lowercase(); lt == "villone" || lt.starts_with("casl") } { continue; }
        if arr_on && !is_sec && backdrop.is_none() && !texname.is_empty() && !texname.starts_with("groove") {
            if !arr_tex.contains_key(texname) {
                let info = d.scene.folder.texture(texname).map(|t| {
                    let (mips, levels) = texture_mips(&t);
                    let cutout = has_cutout(&t);
                    ArrTex { w: t.w, h: t.h, levels, cutout, foliage: bake::surface::is_foliage_tex(&t), veg: bake::surface::is_veg_tex(&t), mips, clamp: clamp_of(texname, cutout) }
                });
                if info.is_some() { ntex += 1; }
                arr_tex.insert(texname.to_string(), info);
            }
            let ntri = p.pos.len() / 3;
            if let Some(info) = arr_tex.get(texname).unwrap().as_ref() {
                if !arr_assign.contains_key(&p.tex) {
                    let (grade, foliage) = if object {
                        if info.foliage { (bake::surface::foliage_grade(&d.cfg.track), true) } else { ((1.0, 0.0), false) }
                    } else { (bake::surface::track_grade(&d.cfg.track, &texname.to_lowercase(), info.veg), false) };
                    let light = if object && !foliage { Light::Object } else { Light::Track };
                    let mut m = TrackMaterial::new(&g, light, grade, Some(Handle::default()), info.cutout, 1.0);
                    if light == Light::Track { m = m.with_shadow(&shadow); }
                    let key = format!("{:?}|{}x{}|{}|{:?}", m.p, info.w, info.h, info.levels, info.clamp);
                    let gi = *arr_by_key.entry(key).or_insert_with(|| { arr_groups.push(ArrGroup { mat: m, w: info.w, h: info.h, levels: info.levels, names: Vec::new(), layer_of: HashMap::new(), clamp: info.clamp }); arr_groups.len() - 1 });
                    let grp = &mut arr_groups[gi];
                    let layer = match grp.layer_of.get(texname) { Some(l) => *l, None => { let l = grp.names.len() as u32; grp.names.push(texname.to_string()); grp.layer_of.insert(texname.to_string(), l); l } };
                    arr_assign.insert(p.tex.clone(), (gi, layer));
                }
                let (gi, layer) = arr_assign[&p.tex];
                let (lo, hi, hd) = part_bounds(p);
                let pc = bevy::camera::primitives::Aabb::from_min_max(lo, hi).center;
                let (cx, cz) = ((p.pos[0][0] + p.pos[1][0] + p.pos[2][0]) / 3.0, (p.pos[0][2] + p.pos[1][2] + p.pos[2][2]) / 3.0);
                let roles: &[(bool, bool)] = if is_main && is_fine { &[(true, false), (false, true)] } else { &[(is_main, is_fine)] };
                for &(rm, rf) in roles {
                    let reach = if !d.cfg.cull { f32::MAX } else if rm { FOG_FAR + hd } else if object { MIRROR_OBJ_REACH + hd } else { MIRROR_TRACK_REACH + hd };
                    let cs = if rm && coarse { main_cell } else { CELL };
                    let k = (rm, rf, object, bin, (cx / cs).floor() as i32, (cz / cs).floor() as i32, if arr_nomerge { gi + 1_000_000 * (1 + arr_merged.len()) } else { gi });
                    let ix = *arr_at.entry(k).or_insert_with(|| { arr_merged.push(ArrMerged { is_main: rm, is_fine: rf, object, bin, group: gi, part: Part { tex: String::new(), ..Default::default() }, uvb: Vec::new(), cull: Vec::new(), parts: Vec::new() }); arr_merged.len() - 1 });
                    let e = &mut arr_merged[ix];
                    e.parts.push((pc, reach));
                    for t in 0..ntri {
                        for i in 3 * t..3 * t + 3 { e.part.pos.push(p.pos[i]); e.part.nrm.push(p.nrm[i]); e.part.uv.push(p.uv[i]); e.part.col.push(p.col[i]); e.part.rank.push(p.rank.get(i).copied().unwrap_or(0)); }
                        e.uvb.extend(std::iter::repeat([layer as f32, 0.0]).take(3));
                        e.cull.extend(std::iter::repeat([pc.x, pc.y, pc.z, reach]).take(3));
                    }
                }
                continue;
            }
        }
        let mut handle = None;
        let mut cutout = false;
        if !texname.is_empty() {
            let entry = img_cache.entry(texname.to_string()).or_insert_with(|| match d.scene.folder.texture(texname) {
                Some(t) => { ntex += 1; let cut = has_cutout(&t); let mut im = texture_image(&t); clamp_to_edges(&mut im, clamp_of(texname, cut)); (images.add(im), cut) }
                None => { nmiss += 1; (Handle::default(), false) }
            }).clone();
            if entry.0 != Handle::default() { handle = Some(entry.0); cutout = entry.1; }
        }
        let mut part = p.clone();
        if handle.is_none() && !texname.is_empty() {
            for c in part.col.iter_mut() { *c = [0.5, 0.5, 0.5]; }
        }
        let groove = texname.starts_with("groove") && handle.is_some();
        let key = p.tex.clone();
        let track_name = d.cfg.track.clone();
        let build = |handle: Option<Handle<Image>>| -> TrackMaterial {
            let tex_rgba = if texname.is_empty() { None } else { d.scene.folder.texture(texname) };
            let (grade, foliage) = if object {
                if tex_rgba.as_ref().map_or(false, |t| bake::surface::is_foliage_tex(t)) { (bake::surface::foliage_grade(&track_name), true) } else { ((1.0, 0.0), false) }
            } else { (bake::surface::track_grade(&track_name, &texname.to_lowercase(), tex_rgba.as_ref().map_or(false, |t| bake::surface::is_veg_tex(t))), false) };
            let light = if object && !foliage { Light::Object } else { Light::Track };
            let m = TrackMaterial::new(&g, light, grade, handle, cutout && !groove, if groove { 0.22 } else { 1.0 });
            let m = if let Some(b) = &backdrop { m.backdrop(b.one_sided) } else { m };
            let m = if is_sec { m.sec_single_sided() } else { m };
            if light == Light::Track && !groove { m.with_shadow(&shadow) } else { m }
        };
        let mh = match mat_cache.get(&key).cloned() {
            Some(h) => h,
            None => { let h = tmats.add(build(handle)); mat_cache.insert(key, h.clone()); h }
        };
        let mesh = meshes.add(part_mesh(&part));
        let (_, _, half_diag) = part_bounds(p);
        let reach = if d.cfg.cull { Some(range(FOG_FAR + half_diag)) } else { None };
        let (main_layer, mirror_layer, mirror_reach) = if object { (LAYER_OBJ, LAYER_OBJ_MIRROR, MIRROR_OBJ_REACH) } else { (LAYER_TRACK, LAYER_TRACK_MIRROR, MIRROR_TRACK_REACH) };
        if is_main {
            let mut e = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mh.clone()), Transform::default(), RenderLayers::layer(main_layer)));
            if let Some(r) = reach { e.insert(r); }
            if backdrop.is_none() && bin != -1 { e.insert(LapBin { bin, object, mirror: false }); }
            if let Some(b) = backdrop { e.insert(b); }
        }
        if is_fine && backdrop.is_none() { mirror_specs.0.push((mesh, mh, mirror_layer, if d.cfg.cull { Some(mirror_reach + half_diag) } else { None }, (bin != -1).then_some(LapBin { bin, object, mirror: true }), None)); }
    }
    let mut mirror_arr = MirrorArr::default();
    if arr_on {
        let mut group_mats: Vec<Handle<TrackArrayMaterial>> = Vec::new();
        for grp in &arr_groups {
            let mut data = Vec::new();
            for n in &grp.names { data.extend_from_slice(&arr_tex[n].as_ref().unwrap().mips); }
            let mut img = image_from_mips(grp.w, grp.h, grp.names.len() as u32, data, grp.levels);
            clamp_to_edges(&mut img, grp.clamp);
            img.texture_view_descriptor = Some(bevy::render::render_resource::TextureViewDescriptor { dimension: Some(bevy::render::render_resource::TextureViewDimension::D2Array), ..default() });
            group_mats.push(amats.add(TrackArrayMaterial::from_material(&grp.mat, images.add(img))));
        }
        eprintln!("racer_view: texture arrays: {} groups, {} merged meshes", arr_groups.len(), arr_merged.len());
        for m in arr_merged.drain(..) {
            let mesh_data = part_mesh(&m.part);
            let mut mesh_data = mesh_data;
            mesh_data.insert_attribute(Mesh::ATTRIBUTE_UV_1, m.uvb);
            mesh_data.insert_attribute(Mesh::ATTRIBUTE_TANGENT, m.cull);
            let mesh = meshes.add(mesh_data);
            let (lo, hi, _) = part_bounds(&m.part);
            let mc = bevy::camera::primitives::Aabb::from_min_max(lo, hi).center;
            let union = m.parts.iter().map(|(c, r)| r + (*c - mc).length()).fold(0.0f32, f32::max) * 1.0001 + 1.0;
            let reach = if d.cfg.cull { Some(range(union)) } else { None };
            let (main_layer, mirror_layer) = if m.object { (LAYER_OBJ, LAYER_OBJ_MIRROR) } else { (LAYER_TRACK, LAYER_TRACK_MIRROR) };
            let mh = group_mats[m.group].clone();
            if m.is_main {
                let mut e = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mh.clone()), Transform::default(), RenderLayers::layer(main_layer), bevy::render::batching::NoAutomaticBatching));
                if let Some(r) = reach { e.insert(r); }
                if m.bin != -1 { e.insert(LapBin { bin: m.bin, object: m.object, mirror: false }); }
            }
            if m.is_fine { mirror_arr.0.push((mesh, mh, mirror_layer, if d.cfg.cull { Some(union) } else { None }, (m.bin != -1).then_some(LapBin { bin: m.bin, object: m.object, mirror: true }))); }
        }
    }
    commands.insert_resource(mirror_arr);
    let mut nspr = 0;
    let no_sprites = std::env::var_os("RV_NO_SPRITES").is_some();
    let spr_base = d.baked.iter().chain(d.baked_main.iter()).flat_map(|p| p.rank.iter().copied()).max().map_or(bake::SPRITE_RANK, |m| m.saturating_add(1).max(bake::SPRITE_RANK));
    let spr_rank: HashMap<usize, u16> = if bake::ties_by_draw() { HashMap::new() } else {
        let pos: Vec<[f32; 3]> = d.scene.sprites.iter().map(|s| s.pos).collect();
        d.scene.sprites.iter().zip(bake::sprite_ranks(&pos, spr_base)).map(|(s, r)| (s as *const _ as usize, r)).collect()
    };
    for (tex, bin, group) in crate::sprites::group_lap(&d.scene.sprites, &d.scene.sprite_sets, cell(), d.scene.lap.as_ref().filter(|_| d.cfg.cull)) {
        if no_sprites { continue; }
        let Some(t) = d.scene.folder.texture(&tex) else { continue };
        let handle = img_cache.entry(tex.clone()).or_insert_with(|| (images.add(texture_image(&t)), has_cutout(&t))).0.clone();
        let mh = mat_cache.entry(format!("{tex}#sprite")).or_insert_with(|| tmats.add(TrackMaterial::new(&g, Light::Unlit, (1.0, 0.0), Some(handle), true, 1.0))).clone();
        let items: Vec<(Vec3, f32, f32, Option<[f32; 6]>)> = group.iter().map(|s| (Vec3::from(s.pos), s.w, s.h, s.cross)).collect();
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for s in &group { let h = 0.5 * s.w.max(s.h); lo = lo.min(Vec3::from(s.pos) - Vec3::splat(h)); hi = hi.max(Vec3::from(s.pos) + Vec3::new(h, s.h, h)); }
        let (centre, radius) = (0.5 * (lo + hi), 0.5 * (hi - lo).length());
        let ranks: Vec<u16> = group.iter().map(|s| spr_rank.get(&(*s as *const _ as usize)).copied().unwrap_or(bake::SPRITE_RANK)).collect();
        let mesh = meshes.add(crate::sprites::cell_mesh(&items, &ranks));
        nspr += items.len();
        let r = if d.cfg.cull { Some(range(crate::sprites::REACH + radius)) } else { None };
        let mut e = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mh.clone()), Transform::default(), RenderLayers::layer(LAYER_OBJ), crate::sprites::SpriteCell { items, mesh: mesh.clone(), centre, radius }));
        if let Some(r) = r { e.insert(r); }
        if bin != -1 { e.insert(LapBin { bin, object: true, mirror: false }); }
        mirror_specs.0.push((mesh, mh, LAYER_OBJ_MIRROR, if d.cfg.cull { Some(crate::sprites::MIRROR_REACH + radius) } else { None }, (bin != -1).then_some(LapBin { bin, object: true, mirror: true }), None));
    }
    eprintln!("racer_view: {ntex} textures decoded, {nmiss} named but not found; {nspr} sprites");
    let mut cmats: HashMap<String, Handle<Image>> = HashMap::new();
    let mut shared: HashMap<String, Handle<TrackMaterial>> = HashMap::new();
    let own = std::env::var_os("RV_SHAREMATS").is_none();
    let mut rigging = Rigging::default();
    commands.insert_resource(mirror_specs);
    let lot_model: Option<&CarModel> = d.cockpit.as_ref().or_else(|| d.models.first().filter(|m| m.interior.is_some()));
    let own_kind = if d.cockpit.is_none() { d.models.first().and_then(|m| m.interior.as_ref()).map(|_| PitKind::Lotus) } else if d.team.is_some() { Some(PitKind::Team) } else { Some(PitKind::StandIn) };
    let mut field_teams: Vec<(usize, crate::teamcockpit::Team)> = Vec::new();
    let names: Vec<&str> = d.models.iter().map(|m| m.name.as_str()).collect();
    let t_pits = std::time::Instant::now();
    let (mut pit_plan, mut pit_of) = plan_pits(&names, own_kind, d.all_cockpits, |k| {
        let m = &d.models[k];
        if m.interior.is_some() { return PitKind::Lotus; }
        let team = d.entrants.field.get(k - 1).zip(lot_model).filter(|_| std::env::var_os("RV_LOTUS_COCKPIT").is_none())
            .and_then(|(spec, lot)| team_for(&d.cfg.data_root, &cars::cache_dir(), spec, Some(m), lot));
        match team { Some(t) => { field_teams.push((k, t)); PitKind::Team } None => PitKind::StandIn }
    });
    if !pit_plan.iter().any(|p| p.0 == PitKind::Lotus) {
        if let Some(k) = (1..d.models.len()).find(|&k| d.models[k].interior.is_some()) {
            pit_plan.push((PitKind::Lotus, k));
            for j in 1..d.models.len() { if d.models[j].name == d.models[k].name { pit_of[j] = Some(pit_plan.len() - 1); } }
        }
    }
    if pit_plan.len() > 1 { eprintln!("racer_view: R-23: {} cockpits for {} cars ({:.1} s)", pit_plan.len(), d.models.len(), t_pits.elapsed().as_secs_f32()); }
    let kind_of = |k: usize| pit_of.get(k).copied().flatten().map(|p| pit_plan[p].0);
    let mut helmet_mats = HelmetMats::default();
    for (k, m) in d.models.iter().enumerate() {
        let root = commands.spawn((Transform::default(), Visibility::default(), CarRoot(k))).id();
        let body_node = commands.spawn((Transform::default(), Visibility::default(), BodyNode(k))).id();
        commands.entity(root).add_child(body_node);
        rigging.roots.push(root);
        rigging.pose_ix.push(d.pose_ix.get(k).copied().unwrap_or(k.wrapping_sub(1)));
        rigging.bodies.push(body_node);
        let hide: Vec<usize> = std::env::var("RV_HIDE_PART").ok().map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
        let kind = kind_of(k);
        let own_driver = matches!(kind, Some(PitKind::Team | PitKind::StandIn));
        let nbody = m.body.len();
        for (pi, (p, is_driver)) in m.body.iter().map(|p| (p, (own_driver && (kind == Some(PitKind::Team) || cars::is_driver_part(&p.tex) || cars::is_own_steering_wheel(&p.tex))) || (kind == Some(PitKind::Lotus) && p.tex.eq_ignore_ascii_case("lotshift") && m.interior.as_ref().is_some_and(|i| i.shifter.is_some())))).chain(m.driver.iter().map(|p| (p, true))).enumerate() {
            let is_driver_mesh = pi >= nbody || cars::is_driver_part(&p.tex);
            if (k == 0 || std::env::var("RV_LIST_PARTS").map_or(false, |v| v == "all")) && std::env::var_os("RV_LIST_PARTS").is_some() { eprintln!("car {k} part {pi}: tex '{}' {} tris", p.tex, p.pos.len() / 3); }
            if std::env::var("RV_HIDE_TEX").map_or(false, |v| v.split(',').any(|t| !t.is_empty() && t == p.tex)) { continue; }
            if p.pos.is_empty() || (k == 0 && hide.contains(&pi)) { continue; }
            let mut part = p.clone();
            let tex = if p.tex.is_empty() { None } else { m.textures.texture(&p.tex) };
            let (handle, cutout) = match tex {
                Some(t) => {
                    let h = cmats.entry(format!("{}:{}", m.name, p.tex)).or_insert_with(|| images.add(texture_image(&t))).clone();
                    for c in part.col.iter_mut() { *c = [1.0; 3]; }
                    (Some(h), has_cutout(&t))
                }
                None => (None, false),
            };
            let (grade, spec) = if p.tex == "axlelot" { ((1.1, 0.55), 0.30) } else if p.tex == "pipe3" { ((1.15, 0.6), 0.25) } else if is_driver_mesh { ((1.2, 0.55), 0.10) } else if k == 0 { ((1.2, 0.78), 0.08) } else { ((1.25, 0.78), 0.10) };
            let helmet = cars::is_helmet_part(&p.tex);
            let mh = if helmet {
                let h = tmats.add(TrackMaterial::new_car(&g, grade, spec, handle.clone(), cutout).with_shadow(&shadow).helmet(crate::helmets::colour(helmet_src(d, k), d.cfg.colour, None)));
                helmet_mats.mats.push((k, h.clone()));
                h
            } else if own { tmats.add(TrackMaterial::new_car(&g, grade, spec, handle, cutout).with_shadow(&shadow)) } else { shared.entry(format!("{k}|{handle:?}|{grade:?}|{spec}|{cutout}")).or_insert_with(|| tmats.add(TrackMaterial::new_car(&g, grade, spec, handle.clone(), cutout).with_shadow(&shadow))).clone() };
            if kind == Some(PitKind::Team) && !is_driver_mesh && !cars::is_own_steering_wheel(&p.tex) && !p.tex.to_lowercase().contains("glas") && cockpit_slice() {
                let team = if k == 0 { d.team.as_ref() } else { field_teams.iter().find(|t| t.0 == k).map(|t| &t.1) };
                let mirror = team.is_some_and(|t| t.interior.mirrors.iter().any(|m| m.tex.eq_ignore_ascii_case(&p.tex))) || crate::teamcockpit::is_static_mirror(&p.tex.to_lowercase());
                if let Some(cut) = team.map(|t| t.maxlat).filter(|_| !mirror) {
                    let far = lateral_split(&part, cut).1;
                    if !far.pos.is_empty() {
                        let fe = commands.spawn((Mesh3d(meshes.add(part_mesh_rank(&far, pi as u32 + 1))), MeshMaterial3d(mh.clone()), Transform::from_translation(Vec3::from(m.body_off)), RenderLayers::layer(LAYER_CAR), Visibility::Hidden)).id();
                        rigging.flank.push((k, fe));
                        commands.entity(body_node).add_child(fe);
                    }
                }
            }
            if kind == Some(PitKind::Lotus) && !is_driver_mesh && !matches!(p.tex.as_str(), "axlelot" | "pipe3") && cockpit_slice() {
                let (near, far) = lateral_split(&part, COCKPIT_MAXLAT);
                if !far.pos.is_empty() {
                    let fe = commands.spawn((Mesh3d(meshes.add(part_mesh_rank(&far, pi as u32 + 1))), MeshMaterial3d(mh.clone()), Transform::from_translation(Vec3::from(m.body_off)), RenderLayers::from_layers(&[LAYER_CAR, LAYER_SHADOW, if k == 0 { LAYER_OWN_MIRROR } else { LAYER_CAR_MIRROR }]))).id();
                    rigging.far_body.push((k, fe));
                    commands.entity(body_node).add_child(fe);
                    part = near;
                    if part.pos.is_empty() { continue; }
                }
            }
            let e = commands.spawn((Mesh3d(meshes.add(part_mesh_rank(&part, pi as u32 + 1))), MeshMaterial3d(mh), Transform::from_translation(Vec3::from(m.body_off)), RenderLayers::from_layers(&[LAYER_CAR, LAYER_SHADOW, if k == 0 { LAYER_OWN_MIRROR } else { LAYER_CAR_MIRROR }]))).id();
            rigging.car_parts.push((k, e));
            if is_driver && k > 0 && kind == Some(PitKind::Team) && !is_driver_mesh && !cars::is_own_steering_wheel(&p.tex) { rigging.body_hide.push((k, e)); }
            else if is_driver { commands.entity(e).insert(DriverPart); rigging.drivers.push((k, e)); if is_driver_mesh { rigging.driver_figs.push((k, e)); } }
            commands.entity(body_node).add_child(e);
        }
        if k == 0 && d.team.is_some() {
            if let Some(lot) = &d.cockpit {
                for (li, p) in lot.body.iter().enumerate().filter(|(_, p)| !p.pos.is_empty()) {
                    let mut part = p.clone();
                    let (handle, cutout) = match if p.tex.is_empty() { None } else { lot.textures.texture(&p.tex) } {
                        Some(t) => {
                            let h = cmats.entry(format!("{}:{}", lot.name, p.tex)).or_insert_with(|| images.add(texture_image(&t))).clone();
                            for c in part.col.iter_mut() { *c = [1.0; 3]; }
                            (Some(h), has_cutout(&t))
                        }
                        None => (None, false),
                    };
                    let (grade, spec) = if p.tex == "axlelot" { ((1.1, 0.55), 0.30) } else if p.tex == "pipe3" { ((1.15, 0.6), 0.25) } else { ((1.2, 0.78), 0.08) };
                    let mh = tmats.add(TrackMaterial::new_car(&g, grade, spec, handle, cutout).with_shadow(&shadow));
                    let e = commands.spawn((Mesh3d(meshes.add(part_mesh_rank(&part, li as u32 + 1))), MeshMaterial3d(mh), Transform::from_translation(Vec3::from(lot.body_off)), RenderLayers::layer(LAYER_OWN_MIRROR))).id();
                    commands.entity(body_node).add_child(e);
                    rigging.own_tail.push(e);
                }
            }
        }
        let mut wrank = (m.body.len() + m.driver.len()) as u32 + 1;
        for (wk, (wx, wz, front, r, hw)) in m.wheelspec.into_iter().enumerate() {
            let at = Transform::from_xyz(wx, r, wz);
            let wheel = commands.spawn((at, Visibility::default())).id();
            rigging.wheels.push((wheel, k, front, Vec3::new(wx, r, wz), wk));
            let parts: Vec<Part> = if m.wheels.get(wk).map_or(true, |w| w.is_empty()) {
                let (pos, nrm, col) = cars::wheel_mesh(r, hw);
                vec![Part { tex: String::new(), uv: vec![[0.0, 0.0]; pos.len()], col, pos, nrm, ..Default::default() }]
            } else { m.wheels[wk].clone() };
            for p in parts {
                                let mut part = p.clone();
                let (handle, cutout) = match if p.tex.is_empty() { None } else { m.textures.texture(&p.tex) } {
                    Some(t) => {
                        let h = cmats.entry(format!("{}:{}", m.name, p.tex)).or_insert_with(|| images.add(texture_image(&t))).clone();
                        for c in part.col.iter_mut() { *c = [1.0; 3]; }
                        (Some(h), has_cutout(&t))
                    }
                    None => { for c in part.col.iter_mut() { *c = cars::wheel_tint(&m.name); } (None, false) }
                };
                let wamb = if k == 0 && m.name == "Lotus" { 0.75 } else { 0.0 };
                let mh = if own { tmats.add(TrackMaterial::new_car(&g, (1.0, wamb), 0.0, handle, cutout).with_shadow(&shadow)) } else { shared.entry(format!("{k}|w|{handle:?}|{cutout}")).or_insert_with(|| tmats.add(TrackMaterial::new_car(&g, (1.0, wamb), 0.0, handle.clone(), cutout).with_shadow(&shadow))).clone() };
                let e = commands.spawn((Mesh3d(meshes.add(part_mesh_rank(&part, wrank))), MeshMaterial3d(mh), Transform::default(), RenderLayers::from_layers(&[LAYER_CAR, LAYER_SHADOW, if k == 0 { LAYER_OWN_MIRROR } else { LAYER_CAR_MIRROR }]))).id();
                rigging.car_parts.push((k, e));
                wrank += 1;
                commands.entity(wheel).add_child(e);
            }
            commands.entity(root).add_child(wheel);
        }
    }
    let mirror_imgs: Vec<(f32, Handle<Image>)> = [1.0f32, -1.0].iter().map(|s| (*s, images.add(Image::new_target_texture(MIRROR_PX, MIRROR_PX, TextureFormat::Rgba8Unorm, Some(TextureFormat::Rgba8UnormSrgb))))).collect();
    let mut pit_ix: Vec<Option<usize>> = vec![None; pit_plan.len()];
    for (pi_, &(kind, car)) in pit_plan.iter().enumerate() {
        let m = if kind == PitKind::Lotus { &d.models[car] } else if let Some(l) = lot_model { l } else { continue };
        let team = if pi_ == 0 { d.team.as_ref() } else { field_teams.iter().find(|t| t.0 == car).map(|t| &t.1) };
        let Some(int) = team.map(|t| &t.interior).or(m.interior.as_ref()) else { continue };
        let (tex_folder, cname) = match team { Some(t) => (&t.textures, t.name.as_str()), None => (&m.textures, m.name.as_str()) };
        let local = Transform::from_translation(Vec3::from(m.body_off) + team.map_or(Vec3::ZERO, |t| t.seat));
        let croot = commands.spawn((local, Visibility::Hidden)).id();
        let mut pit = Pit { root: croot, local, levers: Vec::new(), team_dials: Vec::new(), steer_node: None, needles: Vec::new(), sleeves: Vec::new(), hands: Vec::new(), sw_center: Vec3::ZERO, lamps: Vec::new(), seat: team.map_or(Vec3::ZERO, |t| t.seat), view: team.map_or_else(|| crate::teamcockpit::viewpoint("Lotus"), |t| t.view) };
        let mut crank = 0u32;
        let flat_on = std::cell::Cell::new(false);
        let flat55 = team.and_then(|t| t.flat);
        let wtop = team.is_some_and(|t| team_wheel_top(&t.name));
        let near_on = std::cell::Cell::new(false);
        let mut spawn_part = |commands: &mut Commands, p: &Part, grade: Option<(f32, f32)>| -> Option<Entity> {
            if p.pos.is_empty() { return None; }
            if std::env::var("RV_HIDE_TEX").map_or(false, |v| v.split(',').any(|t| !t.is_empty() && t == p.tex)) { return None; }
            crank += 1;
            let mut part = p.clone();
            let found = if p.tex.is_empty() { None } else if p.tex == "lotarms" && m.suit_arms.is_some() { m.suit_arms.clone() } else { tex_folder.texture(&p.tex) };
            let (handle, cutout) = match found {
                Some(t) => {
                    let h = cmats.entry(format!("{}:{}", cname, p.tex)).or_insert_with(|| images.add(texture_image(&t))).clone();
                    for c in part.col.iter_mut() { *c = [1.0; 3]; }
                    (Some(h), has_cutout(&t) && !matches!(p.tex.as_str(), "dash7" | "dash7a" | "ldashr") && !(team.is_some() && crate::teamcockpit::is_dash_tex(&p.tex)))
                }
                None => (None, false),
            };
            let mh = tmats.add(if flat_on.get() { TrackMaterial::new(&g, Light::Object, flat55.unwrap_or((0.88, 0.22)), handle, cutout, 1.0) } else { TrackMaterial::new(&g, if grade.is_some() { Light::Track } else { Light::Unlit }, grade.unwrap_or((1.0, 0.0)), handle, cutout, 1.0) }.near_half(near_on.get()));
            Some(commands.spawn((Mesh3d(meshes.add(part_mesh_rank(&part, crank))), MeshMaterial3d(mh), Transform::default(), RenderLayers::layer(1))).id())
        };
        let dash_light = team.map_or(DASH_LIGHT, |t| Some(t.grade));
        let lgf = |i: usize| if team.is_none() { [Some(LOTUS_WHEEL_LIGHT), Some(LOTUS_GLOVE_LIGHT), Some(LOTUS_SLEEVE_LIGHT), Some(LOTUS_MIRROR_LIGHT)][i / 2] } else { None };
        for (p, lg) in int.dash.iter().chain(&int.gauges).map(|p| (p, dash_light)).chain(int.mirrors.iter().filter(|p| !(team.is_some() && p.tex.eq_ignore_ascii_case(int.glass_tex))).map(|p| (p, lgf(6)))) {
            flat_on.set(flat55.is_some() && lg.is_some() && int.dash.iter().any(|d| std::ptr::eq(d, p)));
            if let Some(e) = spawn_part(&mut commands, p, lg) { commands.entity(croot).add_child(e); }
            flat_on.set(false);
        }
        let node = commands.spawn((Transform::from_translation(int.sw_center), Visibility::default())).id();
        commands.entity(croot).add_child(node);
        let arm_grade = team.map(|t| t.arm_grade.or(if std::env::var_os("RV_TEAM67_HAND_UNLIT").is_none() { Some(LOTUS_GLOVE_LIGHT) } else { None })).unwrap_or(lgf(4));
        let glove_grade = if team.is_some() { arm_grade } else { None };
        near_on.set(wtop);
        for (p, lg, hi) in int.steer.iter().map(|p| (p, if team.is_some() && std::env::var_os("RV_TEAM_WHEEL_UNLIT").is_none() { Some(TEAM_WHEEL_LIGHT) } else { lgf(0) }, None)).chain(int.hands.iter().enumerate().map(|(i, p)| (p, glove_grade.or(lgf(2)), Some(i)))) {
            if let Some(e) = spawn_part(&mut commands, p, lg) {
                commands.entity(e).insert(Transform::from_translation(-int.sw_center)); commands.entity(node).add_child(e);
                if let Some(split) = hi.and_then(|i| int.hand_split.get(i)) { pit.hands.push((e, p.clone(), *split)); }
            }
        }
        near_on.set(false);
        pit.steer_node = Some((node, int.sw_axis));
        pit.sw_center = int.sw_center;
        for sl in &int.sleeves {
            if let Some(e) = spawn_part(&mut commands, &sl.part, arm_grade) { commands.entity(croot).add_child(e); pit.sleeves.push((e, sl.clone())); }
        }
        if kind == PitKind::Lotus {
            for (k, mk) in d.models.iter().enumerate().filter(|(_, mk)| mk.name == m.name && mk.interior.is_some()) {
                let chase_node = commands.spawn((Transform::from_translation(Vec3::from(mk.body_off)), Visibility::default())).id();
                commands.entity(rigging.bodies[k]).add_child(chase_node);
                rigging.drivers.push((k, chase_node));
                for p in &int.mirrors {
                    if let Some(e) = spawn_part(&mut commands, p, None) { commands.entity(e).remove::<RenderLayers>(); commands.entity(chase_node).add_child(e); }
                }
            }
        }
        if let Some(sh) = &int.shifter {
            for p in &sh.parts {
                if p.pos.is_empty() { continue; }
                let mut part = p.clone();
                let handle = tex_folder.texture(&p.tex).map(|t| { for c in part.col.iter_mut() { *c = [1.0; 3]; } cmats.entry(format!("{}:{}:lever", cname, p.tex)).or_insert_with(|| { let mut solid: racer_data::mip::Rgba = (*t).clone(); for px in solid.px.chunks_exact_mut(4) { px[3] = 255; } images.add(texture_image(&solid)) }).clone() });
                let lm = TrackMaterial::new(&g, Light::Track, LEVER_LIGHT, handle, false, 1.0);
                let mh = tmats.add(if int.hand_split.is_empty() || team.is_some() { lm.over_all() } else { lm }.near_half(wtop));
                let e = commands.spawn((Mesh3d(meshes.add(part_mesh(&part))), MeshMaterial3d(mh), Transform::default(), RenderLayers::layer(1))).id();
                commands.entity(croot).add_child(e);
                pit.levers.push((e, sh.clone()));
            }
        }
        if let Some(f) = &int.lamp {
            if std::env::var_os("RV_NO_NEEDLES").is_none() {
                for (i, col) in crate::band::BRAKE_LAMP_COL.iter().enumerate() {
                    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
                    let pos = f.disc((int.tach_lift - 0.0005).max(0.0025), 16);
                    let n = pos.len();
                    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
                    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![f.n.to_array(); n]);
                    let e = commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(mats.add(StandardMaterial { base_color: Color::srgb(col.0, col.1, col.2), unlit: true, cull_mode: None, double_sided: true, ..default() })), Transform::from_translation(f.c), Visibility::Hidden, RenderLayers::layer(1))).id();
                    commands.entity(croot).add_child(e);
                    pit.lamps.push((e, i as u8 + 1));
                }
            }
        }
        let mut needles: Vec<(Entity, Needle)> = Vec::new();
        let mut needle = |commands: &mut Commands, f: &crate::interior::DialFrame, kind: NeedleKind, (tip, tail, w0, w1): (f32, f32, f32, f32), col: Color, lift: f32| {
            if std::env::var_os("RV_NO_NEEDLES").is_some() { return; }
            let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
            let pos = f.needle(tip, tail, w0, w1, lift);
            let n = pos.len();
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![f.n.to_array(); n]);
            let e = commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(mats.add(StandardMaterial { base_color: col, unlit: true, cull_mode: None, double_sided: true, ..default() })), Transform::from_translation(f.c), RenderLayers::layer(1))).id();
            commands.entity(croot).add_child(e);
            needles.push((e, Needle { frame: *f, kind }));
        };
        if let (Some(f), Some((d0, dk, lo, hi))) = (&int.tach, int.team_tach) { needle(&mut commands, f, NeedleKind::TeamTach(d0, dk, lo, hi), (0.80, 0.20, 0.040, 0.015), Color::srgb(0.96, 0.96, 0.94), int.tach_lift); }
        for (i, (sym, sc, f)) in int.team_dials.iter().enumerate() {
            pit.team_dials.push((*sym, sc.clone()));
            needle(&mut commands, f, NeedleKind::TeamDial(pit.team_dials.len() - 1), (0.78, 0.22, 0.045, 0.018), Color::srgb(0.96, 0.96, 0.94), 0.003);
            let _ = i;
        }
        if int.team_tach.is_none() {
        if let Some(f) = &int.tach { needle(&mut commands, f, NeedleKind::Tell, (0.80, 0.30, 0.040, 0.018), Color::srgb(0.85, 0.06, 0.05), 0.002); }
        if let Some(f) = &int.tach { needle(&mut commands, f, NeedleKind::Tach, (0.86, 0.32, 0.040, 0.016), Color::srgb(0.96, 0.96, 0.94), 0.0035); }
        for (i, f) in &int.dials { needle(&mut commands, f, NeedleKind::Dial(*i), (0.78, 0.22, 0.045, 0.018), Color::srgb(0.96, 0.96, 0.94), 0.003); }
        }
        for gl in (if team.is_some() { crate::interior::glass_quads } else { crate::interior::glass })(&int.mirrors, pit.view.eye, int.glass_tex) {
            let cam_side = if MIRROR_CROSSED { -gl.side } else { gl.side };
            let Some((_, img)) = mirror_imgs.iter().find(|(s, _)| *s == cam_side) else { continue };
            let mh = tmats.add(TrackMaterial::new(&g, Light::Glass, (1.0, 0.0), Some(img.clone()), false, 1.0));
            let e = commands.spawn((Mesh3d(meshes.add(part_mesh(&gl.part))), MeshMaterial3d(mh), Transform::default(), RenderLayers::layer(1))).id();
            commands.entity(croot).add_child(e);
        }
        if let Some(t) = team {
            for (p, amul, tex) in t.screens.iter().map(|p| (p, t.screen_alpha, true)).chain(t.glassy.iter().map(|p| (p, crate::teamcockpit::TEAM_WIN_ALPHA, true))).chain(t.visor.iter().map(|p| (p, crate::teamcockpit::VISOR_ALPHA, false))) {
                if p.pos.is_empty() { continue; }
                let mut part = p.clone();
                let handle = if tex { tex_folder.texture(&p.tex).map(|tx| { for c in part.col.iter_mut() { *c = [1.0; 3]; } cmats.entry(format!("{}:{}#screen", cname, p.tex)).or_insert_with(|| images.add(texture_image(&tx))).clone() }) } else { None };
                let mut m = TrackMaterial::new_car(&g, (1.0, if tex { t.screen_fill } else { 0.7 }), 0.35, handle, false);
                m.p.fog.z = amul;
                m.p.up_factor.y = 1.0;
                m.alpha = AlphaMode::Blend;
                let rank = std::env::var("RV_SCREEN_RANK").ok().and_then(|v| v.parse().ok()).unwrap_or(63);
                let e = commands.spawn((Mesh3d(meshes.add(part_mesh_rank(&part, rank))), MeshMaterial3d(tmats.add(m)), Transform::default(), RenderLayers::layer(1))).id();
                commands.entity(croot).add_child(e);
            }
        } else if crate::interior::lotus_screen_on() {
            let (alpha, bright, fill, sheen) = crate::interior::LOTUS_SCREEN;
            for p in int.screen.iter().filter(|p| !p.pos.is_empty()) {
                let mut part = p.clone();
                let handle = tex_folder.texture(&p.tex).map(|tx| { for c in part.col.iter_mut() { *c = [1.0; 3]; } cmats.entry(format!("{}:{}#screen", cname, p.tex)).or_insert_with(|| images.add(texture_image(&tx))).clone() });
                let mut m = TrackMaterial::new_car(&g, (bright, fill), sheen, handle, false);
                m.p.fog.z = alpha;
                m.alpha = AlphaMode::Blend;
                let e = commands.spawn((Mesh3d(meshes.add(part_mesh_rank(&part, 63))), MeshMaterial3d(tmats.add(m)), Transform::default(), RenderLayers::layer(1))).id();
                commands.entity(croot).add_child(e);
            }
        }
        pit.needles = needles;
        pit_ix[pi_] = Some(rigging.pits.len());
        rigging.pits.push(pit);
    }
    rigging.pit_of = pit_of.iter().map(|p| p.and_then(|p| pit_ix[p])).collect();
    {
        let mat = mats.add(StandardMaterial { base_color: Color::WHITE, unlit: true, cull_mode: None, double_sided: true, alpha_mode: AlphaMode::Blend, ..default() });
        commands.insert_resource(Skid { layer: crate::skid::SkidLayer::new(), mat, cells: Default::default(), generation: 0, upto: None });
    }
    let l = Vec3::from(bake::LIGHTDIR).normalize();
    commands.spawn((DirectionalLight { illuminance: LUX, color: Color::linear_rgb(g.suncol[0], g.suncol[1], g.suncol[2]), shadow_maps_enabled: false, ..default() }, Transform::default().looking_to(-l, Vec3::Y)));
    commands.insert_resource(GlobalAmbientLight { color: Color::linear_rgb(g.ambsky[0] * 0.8, g.ambsky[1] * 0.8, g.ambsky[2] * 0.8), brightness: 120.0, ..default() });
    commands.insert_resource(ClearColor(Color::linear_rgb(bake::srgb_to_linear(g.horizon[0]), bake::srgb_to_linear(g.horizon[1]), bake::srgb_to_linear(g.horizon[2]))));
    if std::env::var("RV_SKY_DOME").map_or(true, |v| v != "0") {
        commands.spawn((Mesh3d(meshes.add(sky_mesh(&g))), MeshMaterial3d(tmats.add(TrackMaterial::sky_dome(&g, bake::cloud(&d.cfg.track)))), Transform::default(), SkyDome));
    } else {
        commands.spawn((Mesh3d(meshes.add(sky_mesh(&g))), MeshMaterial3d(mats.add(StandardMaterial { base_color: Color::WHITE, unlit: true, cull_mode: None, fog_enabled: false, ..default() })), Transform::default(), SkyDome));
    }
    if d.cfg.objects {
        let hz = if crate::skidpad::is_skidpad(&d.cfg.track) { crate::horizon::guessed_ring(&d.scene.folder) } else { crate::horizon::load(&d.scene.folder) };
        if let Some(hz) = hz {
            let tint = crate::horizon::ring_tint(&d.cfg.track);
            let mut nverts = 0;
            for p in &hz.panels {
                let Some(t) = crate::horizon::texture(&d.scene.folder, &p.tex) else { continue };
                let mut im = texture_image(&t);
                let (lo, hi) = p.uv.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), uv| ([lo[0].min(uv[0]), lo[1].min(uv[1])], [hi[0].max(uv[0]), hi[1].max(uv[1])]));
                if seam_clamp_on() { clamp_to_edges(&mut im, uv_fits(lo, hi)); }
                let handle = images.add(im);
                let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
                let n = p.pos.len();
                m.insert_attribute(Mesh::ATTRIBUTE_POSITION, p.pos.clone());
                m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; n]);
                m.insert_attribute(Mesh::ATTRIBUTE_UV_0, p.uv.clone());
                m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; n]);
                nverts += n;
                let mh = tmats.add(TrackMaterial::new_sky(&g, Some(handle), tint, hz.key_sky));
                commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(mh), Transform::default(), HorizonRing(hz.k), bevy::camera::visibility::NoFrustumCulling));
            }
            eprintln!("racer_view: horizon: {} panels, {} vertices, scale {:.4}, {}", hz.panels.len(), nverts, hz.k, if hz.key_sky { "haze keyed out" } else { "own sky" });
        }
    }
    let (w, h) = d.cfg.size;
    let image = Image::new_target_texture(w, h, TextureFormat::Rgba8Unorm, Some(TextureFormat::Rgba8UnormSrgb));
    let handle = images.add(image);
    let target = RenderTarget::Image(handle.clone().into());
    rigging.cam = Some(commands.spawn((
        Camera3d::default(), Hdr, Tonemapping::None, DebandDither::Disabled,
        Projection::Perspective(PerspectiveProjection { fov: camera::CHASE_FOV_DEG.to_radians(), near: camera::CHASE_NEAR, far: camera::FAR, ..default() }),
        target.clone(),
        bevy::pbr::DistanceFog { color: Color::linear_rgb(bake::srgb_to_linear(g.horizon[0]), bake::srgb_to_linear(g.horizon[1]), bake::srgb_to_linear(g.horizon[2])),
            falloff: bevy::pbr::FogFalloff::Linear { start: FOG_START, end: FOG_FAR }, ..default() },
        Transform::default(), RenderLayers::from_layers(&[0, 1, LAYER_OBJ, LAYER_TRACK, LAYER_CAR]),
        MainCam,
    )).id());
    let hdr_off = crate::gfx::hdr_off();
    let want = crate::gfx::view_msaa().map_or(d.cfg.msaa, |m| m.samples());
    let counts = adapter.as_ref().zip(device.as_ref()).map(|(a, dev)| crate::gfx::gpu_sample_counts(a, dev, !hdr_off));
    let (view_msaa, note) = crate::gfx::samples_for(want, |n| counts.as_ref().is_none_or(|c| c.contains(&n)));
    if let Some(t) = note { eprintln!("{t}"); }
    eprintln!("racer_view: anti-aliasing {} (asked {}{}; the GPU offers {}); mirrors and rear view single-sample", view_msaa.samples(), want, if crate::gfx::view_msaa().is_some() { ", RV_MSAA" } else { "" },
              counts.as_ref().map_or("?".into(), |c| format!("{c:?}")));
    let view_msaa = Some(view_msaa);
    if let Some(cam) = rigging.cam { if let Some(m) = view_msaa { commands.entity(cam).insert(m); } if hdr_off { commands.entity(cam).remove::<Hdr>(); } }
    rigging.shadow_cam = Some(commands.spawn((
        Camera3d::default(), Camera { order: -2, clear_color: ClearColorConfig::Custom(Color::WHITE), ..default() }, Tonemapping::None, DebandDither::Disabled, Msaa::Off,
        Projection::Orthographic(OrthographicProjection { near: crate::shadow::NEAR, far: crate::shadow::DEPTH, scaling_mode: bevy::camera::ScalingMode::Fixed { width: 2.0 * crate::shadow::RADIUS, height: 2.0 * crate::shadow::RADIUS }, ..OrthographicProjection::default_3d() }),
        RenderTarget::Image(shadow.map.clone().into()),
        Transform::default(), RenderLayers::layer(LAYER_SHADOW),
    )).id());
    rigging.shadow_info = Some(shadow.info.clone());
    for (side, img) in &mirror_imgs {
        let e = commands.spawn((
            Camera3d::default(), Camera { order: -1, is_active: false, ..default() }, Hdr, Tonemapping::None, DebandDither::Disabled,
            Projection::Perspective(PerspectiveProjection { fov: camera::MIRROR_FOV_DEG.to_radians(), near: camera::MIRROR_NEAR, far: camera::FAR, aspect_ratio: 1.0, ..default() }),
            Msaa::Off,
            RenderTarget::Image(img.clone().into()),
            bevy::pbr::DistanceFog { color: Color::linear_rgb(bake::srgb_to_linear(g.horizon[0]), bake::srgb_to_linear(g.horizon[1]), bake::srgb_to_linear(g.horizon[2])),
                falloff: bevy::pbr::FogFalloff::Linear { start: FOG_START, end: FOG_FAR }, ..default() },
            Transform::default(), RenderLayers::from_layers(&[0, LAYER_OBJ_MIRROR, LAYER_TRACK_MIRROR, LAYER_CAR_MIRROR, LAYER_OWN_MIRROR]), MirrorCam,
        )).id();
        rigging.mirror_cams.push((e, *side));
    }
    let mut hud_img = Image::new_fill(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, &[0, 0, 0, 0], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
    hud_img.sampler = ImageSampler::nearest();
    let hud_handle = images.add(hud_img);
    commands.spawn((Sprite { image: hud_handle.clone(), custom_size: Some(Vec2::new(w as f32, h as f32)), ..default() }, Transform::from_xyz(0.0, 0.0, 0.5)));
    let band = crate::hud::band_on().then(|| crate::band::spawn(&mut commands, &mut images, w, h, &data.0.cfg.track));
    commands.insert_resource(BandView::new(w, h));
    if band.is_some() {
        let fog = bevy::pbr::DistanceFog { color: Color::linear_rgb(bake::srgb_to_linear(g.horizon[0]), bake::srgb_to_linear(g.horizon[1]), bake::srgb_to_linear(g.horizon[2])), falloff: bevy::pbr::FogFalloff::Linear { start: FOG_START, end: FOG_FAR }, ..default() };
        if let Some(bm) = crate::band::spawn_mirror(&mut commands, &mut images, w, h, fog) { commands.insert_resource(bm); }
    }
    commands.insert_resource(HudLayer { canvas: crate::hud::Canvas::new(w as usize, h as usize), font: crate::hud::Font::load(), image: hud_handle, smoke: d.cfg.hud_smoke, drivers: d.entrants.drivers.clone(), last: None, band, banner: crate::sections::Banner::new(&d.cfg.track), fps: crate::hud::FpsMeter::new(d.cfg.show_fps), gpu: Default::default(), label: d.cfg.label.clone(), label_rgb: d.cfg.colour.map(|c| (c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0)), you: d.cfg.label.rsplit_once(": ").map_or(d.cfg.label.as_str(), |x| x.0).to_string() });
    let hud_cam = commands.spawn((Camera2d, Hdr, Camera { order: 10, clear_color: ClearColorConfig::None, ..default() }, target)).id();
    if let Some(m) = view_msaa { commands.entity(hud_cam).insert(m); }
    if hdr_off { commands.entity(hud_cam).remove::<Hdr>(); }
    if crate::gfx::hud_no_writeback() { commands.entity(hud_cam).insert((Tonemapping::None, Camera { order: 10, clear_color: ClearColorConfig::None, msaa_writeback: bevy::camera::MsaaWriteback::Off, ..default() })); }
    if d.cfg.live && d.cfg.shots.is_empty() {
        commands.spawn((Sprite { image: handle.clone(), custom_size: Some(Vec2::new(w as f32, h as f32)), ..default() }, RenderLayers::layer(LAYER_WINDOW), WindowBlit));
        let wc = commands.spawn((Camera2d, Camera { order: 20, clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() }, RenderLayers::layer(LAYER_WINDOW))).id();
        if let Some(m) = crate::gfx::window_msaa() { commands.entity(wc).insert(m); }
    }
    commands.insert_resource(rigging);
    commands.insert_resource(helmet_mats);
    commands.insert_resource(Target(handle));
}

fn report_msaa(mut done: Local<bool>, cams: Query<(&Camera, Option<&Msaa>, Has<MainCam>, Has<MirrorCam>, Has<Camera2d>)>) {
    if *done { return }
    *done = true;
    let s = |m: Option<&Msaa>| m.copied().unwrap_or_default().samples();
    let mut v: Vec<String> = cams.iter().filter_map(|(c, m, main, mirror, two_d)| {
        let name = if main { "3D view" } else if mirror { "mirror" } else if two_d && c.order == 10 { "HUD layer" } else if two_d && c.order == 20 { "window" } else { return None };
        Some(format!("{name} {}", s(m)))
    }).collect();
    v.sort();
    eprintln!("racer_view: camera samples: {}", v.join(", "));
}

const LAYER_WINDOW: usize = 30;

#[derive(Component)]
struct WindowBlit;

fn window_shot(mut commands: Commands, data: Res<Data>, real: Res<Time<Real>>, mut state: Local<(bool, f64)>, mut every: Local<u32>, mut exit: MessageWriter<AppExit>) {
    if !(data.0.cfg.live && data.0.cfg.shots.is_empty()) { return }
    let Some(path) = std::env::var_os("RACER_WINDOW_SHOT").filter(|p| !p.is_empty()) else { return };
    let t = real.elapsed_secs_f64();
    if let Some(dt) = std::env::var("RACER_WINDOW_SHOT_EVERY").ok().and_then(|s| s.parse::<f64>().ok()).filter(|d| *d > 0.0) {
        let at = std::env::var("RACER_WINDOW_SHOT_AFTER").ok().and_then(|s| s.parse::<f64>().ok()).unwrap_or(5.0);
        if t >= at + *every as f64 * dt {
            let p = std::path::PathBuf::from(&path);
            let p = p.with_file_name(format!("{}-{:03}.png", p.file_stem().map_or("shot".into(), |s| s.to_string_lossy()), *every));
            eprintln!("racer_view: window shot {} at {t:.1} s -> {}", *every, p.display());
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(p));
            *every += 1;
        }
        return;
    }
    if !state.0 {
        let at = std::env::var("RACER_WINDOW_SHOT_AFTER").ok().and_then(|s| s.parse::<f64>().ok()).unwrap_or(5.0);
        if t >= at {
            let path = std::path::PathBuf::from(path);
            eprintln!("racer_view: window shot at {t:.1} s -> {}", path.display());
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            *state = (true, t);
        }
    } else if std::env::var("RACER_WINDOW_SHOT_EXIT").is_ok_and(|v| v == "1") && t >= state.1 + 2.0 {
        exit.write(AppExit::Success);
    }
}

fn input_at_window_shot(live: NonSend<LiveSession>, real: Res<Time<Real>>, mut done: Local<bool>) {
    if *done || std::env::var_os("RACER_WINDOW_SHOT").is_none_or(|p| p.is_empty()) { return }
    let at = std::env::var("RACER_WINDOW_SHOT_AFTER").ok().and_then(|s| s.parse::<f64>().ok()).unwrap_or(5.0);
    if real.elapsed_secs_f64() < at { return }
    *done = true;
    let i = &live.last_input;
    eprintln!("racer: input at the window shot: steer {:+.2} throttle {:.2} brake {:.2} ({})", i.steer, i.throttle, i.brake, live.joy.as_ref().map_or("keyboard".to_string(), |j| format!("controller {}", j.name)));
}

fn draw_stat(real: Res<Time<Real>>, cams: Query<(&Camera, Option<&bevy::camera::visibility::VisibleEntities>)>, meshes: Query<(), With<Mesh3d>>, mut done: Local<bool>) {
    let Some(at) = std::env::var("RV_DRAWSTAT").ok().and_then(|s| s.parse::<f64>().ok()) else { return };
    if *done || real.elapsed_secs_f64() < at { return }
    *done = true;
    eprintln!("racer: drawstat: {} Mesh3d entities in the world", meshes.iter().count());
    for (i, (c, v)) in cams.iter().enumerate() {
        eprintln!("racer: drawstat: camera {i} order {} active {} visible meshes {}", c.order, c.is_active, v.map_or(0, |v| v.len(std::any::TypeId::of::<Mesh3d>())));
    }
}

fn window_frame_time(data: Res<Data>, real: Res<Time<Real>>, mut st: Local<(Vec<f32>, bool)>, mut exit: MessageWriter<AppExit>) {
    if !(data.0.cfg.live && data.0.cfg.shots.is_empty()) || st.1 { return }
    let Some(end) = std::env::var("RACER_FRAMETIME").ok().and_then(|s| s.parse::<f64>().ok()) else { return };
    let t = real.elapsed_secs_f64();
    if t >= 3.0 && t <= end { st.0.push(real.delta_secs() * 1000.0); }
    if t > end {
        st.1 = true;
        let mut s = std::mem::take(&mut st.0);
        s.sort_by(|a, b| a.total_cmp(b));
        if s.is_empty() { eprintln!("racer: window frame time over 0 frames"); } else {
            let at = |p: f32| s[(((s.len() - 1) as f32) * p).round() as usize];
            eprintln!("racer: window frame time over {} frames: median {:.1} ms, p95 {:.1} ms, max {:.1} ms", s.len(), at(0.5), at(0.95), s[s.len() - 1]);
        }
        if std::env::var("RACER_WINDOW_SHOT_EXIT").is_ok_and(|v| v == "1") { exit.write(AppExit::Success); }
    }
}

fn esc_ends_race(keys: Res<ButtonInput<KeyCode>>, real: Res<Time<Real>>, live: Option<NonSend<LiveSession>>, mut done: Local<bool>, mut exit: MessageWriter<AppExit>) {
    if *done || live.is_some_and(|l| l.source.owns_esc()) { return }
    let hook = std::env::var("RACER_ESC_AT").ok().and_then(|v| v.parse::<f64>().ok()).is_some_and(|t| real.elapsed_secs_f64() >= t);
    if keys.just_pressed(KeyCode::Escape) || hook {
        *done = true;
        eprintln!("racer: Esc -- the race ends");
        exit.write(AppExit::Success);
    }
}

pub fn f11_window_mode(mode: &bevy::window::WindowMode) -> bevy::window::WindowMode {
    use bevy::window::{MonitorSelection, WindowMode};
    match mode {
        WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        _ => WindowMode::Windowed,
    }
}

fn f11_full_screen(keys: Res<ButtonInput<KeyCode>>, mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>) {
    if !keys.just_pressed(KeyCode::F11) { return }
    if let Ok(mut w) = windows.single_mut() {
        w.mode = f11_window_mode(&w.mode);
        eprintln!("racer: F11 -- {}", if matches!(w.mode, bevy::window::WindowMode::Windowed) { "a window" } else { "full screen" });
    }
}

fn fit_window_blit(windows: Query<&Window, With<bevy::window::PrimaryWindow>>, mut q: Query<&mut Sprite, With<WindowBlit>>, data: Res<Data>) {
    let Ok(win) = windows.single() else { return };
    for mut s in &mut q {
        let want = crate::gfx::fit(Vec2::new(win.width(), win.height()), data.0.cfg.size);
        if s.custom_size != Some(want) { s.custom_size = Some(want); }
    }
}

fn follow_sky(cam: Query<&Transform, (With<MainCam>, Without<SkyDome>, Without<HorizonRing>)>, mut sky: Query<&mut Transform, With<SkyDome>>, mut ring: Query<(&mut Transform, &HorizonRing), Without<SkyDome>>) {
    if let (Ok(c), Ok(mut s)) = (cam.single(), sky.single_mut()) { s.translation = c.translation; }
    if let Ok(c) = cam.single() { for (mut t, k) in &mut ring { t.translation = Vec3::new(c.translation.x, (1.0 - k.0) * c.translation.y, c.translation.z); } }
}

#[derive(bevy::ecs::system::SystemParam)]
struct SceneQ<'w, 's> {
    rigging: Res<'w, Rigging>,
    tf: Query<'w, 's, &'static mut Transform>,
    proj: Query<'w, 's, &'static mut Projection>,
    hud: ResMut<'w, HudLayer>,
    images: ResMut<'w, Assets<Image>>,
    vis: Query<'w, 's, &'static mut Visibility>,
    cams: Query<'w, 's, &'static mut Camera>,
    meshes: ResMut<'w, Assets<Mesh>>,
    time: Res<'w, Time<Real>>,
    want_mirror: ResMut<'w, WantMirror>,
    pace: Local<'s, (f32, u32)>,
    level: Res<'w, MirrorLevel>,
    mesh3d: Query<'w, 's, &'static Mesh3d>,
    band_mirror: Option<Res<'w, crate::band::BandMirror>>,
    layers: Query<'w, 's, &'static mut RenderLayers>,
    far: Local<'s, Vec<bool>>,
    head: Res<'w, crate::headtrack::HeadTrack>,
    band_view: Res<'w, BandView>,
}

fn apply(sf: &SceneFrame, dr: &Drawn, view: View, look: camera::Look, ground: Option<&HatGround>, q: &mut SceneQ) {
    let r = &q.rigging;
    let v = viewed_slot(&r.pose_ix, r.roots.len(), dr.focus);
    let pit_ix = r.pit_of.get(v).copied().flatten().or_else(|| r.pit_of.first().copied().flatten());
    let pit = pit_ix.map(|i| &r.pits[i]);
    let inside = view == View::Cockpit && !look.back;
    let head_yaw = if inside { q.head.eye_offset().map_or(0.0, |(rot, _)| { let f = rot * Vec3::NEG_Z; f.x.atan2(-f.z).to_degrees() }) } else { 0.0 };
    let flank = inside && camera::Look { yaw: look.yaw + head_yaw, back: false }.flank() && look_flank_on();
    let mir = |k: usize| if k == 0 { LAYER_OWN_MIRROR } else { LAYER_CAR_MIRROR };
    for (k, e) in &r.far_body {
        let want = if inside && !flank && *k == v { RenderLayers::from_layers(&[LAYER_SHADOW, mir(*k)]) } else { RenderLayers::from_layers(&[LAYER_CAR, LAYER_SHADOW, mir(*k)]) };
        if let Ok(mut l) = q.layers.get_mut(*e) { if *l != want { *l = want; } }
    }
    let back_cam = view == View::Cockpit && look.back;
    for (k, e) in &r.drivers { if let Ok(mut vis) = q.vis.get_mut(*e) { *vis = if inside && *k == v { Visibility::Hidden } else { Visibility::Inherited }; } }
    for (k, e) in &r.flank { if let Ok(mut vis) = q.vis.get_mut(*e) { let want = if flank && *k == v { Visibility::Inherited } else { Visibility::Hidden }; if *vis != want { *vis = want; } } }
    if back_cam { for (_, e) in r.driver_figs.iter().filter(|(k, _)| *k == v) { if let Ok(mut vis) = q.vis.get_mut(*e) { *vis = Visibility::Hidden; } } }
    for e in &r.own_tail { if let Ok(mut vis) = q.vis.get_mut(*e) { let want = if v == 0 { Visibility::Inherited } else { Visibility::Hidden }; if *vis != want { *vis = want; } } }
    q.want_mirror.0 = inside || q.band_mirror.is_some();
    for (i, p) in r.pits.iter().enumerate() { if let Ok(mut vis) = q.vis.get_mut(p.root) { *vis = if inside && Some(i) == pit_ix { Visibility::Inherited } else { Visibility::Hidden }; } }
    if let Some(p) = pit { camera::set_seat(p.seat); camera::set_viewpoint(p.view); }
    if let Some((e, axis)) = pit.and_then(|p| p.steer_node) { if let Ok(mut tf) = q.tf.get_mut(e) { tf.rotation = Quat::from_axis_angle(axis, crate::interior::wheel_angle(forced_steer().unwrap_or(dr.steer_in))); } }
    for (e, b) in pit.iter().flat_map(|p| &p.lamps) { if let Ok(mut vis) = q.vis.get_mut(*e) { *vis = if v == 0 && sf.hud.lamp == *b { Visibility::Inherited } else { Visibility::Hidden }; } }
    for (e, n) in pit.iter().flat_map(|p| &p.needles) {
        let deg = match n.kind { NeedleKind::Tach => crate::interior::tach_deg(dr.rpm), NeedleKind::Tell => crate::interior::tach_deg(dr.peak_rpm.max(dr.rpm)), NeedleKind::TeamTach(d0, dk, lo, hi) => (d0 + dk * dr.rpm.clamp(lo, hi) / 1000.0), NeedleKind::TeamDial(i) => { let (sym, sc) = &pit.unwrap().team_dials[i]; crate::interior::dial_deg(sc, crate::interior::dial_value(sym, dr.rpm / (crate::hud::rev_limit() / crate::hud::REV_LIMIT), sf.hud.engine_c())) } NeedleKind::Dial(i) => { let d = &crate::interior::DIALS[i]; crate::interior::dial_deg(d.scale, crate::interior::dial_value(d.name, dr.rpm, sf.hud.engine_c())) } };
        if let Ok(mut tf) = q.tf.get_mut(*e) { tf.rotation = n.frame.rot(deg); }
    }
    for (k, e) in r.roots.iter().enumerate() {
        let (p, rot) = if k == 0 { (&dr.you, dr.car_rot()) } else {
            match dr.ai.get(r.pose_ix[k]) { Some((p, _)) => (p, camera::body_rot(p.theta, p.pitch, p.roll)), None => continue }
        };
        if let Ok(mut tf) = q.tf.get_mut(*e) { tf.translation = Vec3::new(p.x as f32, p.y as f32, -(p.z as f32)); tf.rotation = rot; }
    }
    for (k, e) in r.bodies.iter().enumerate() {
        if let Ok(mut tf) = q.tf.get_mut(*e) { tf.rotation = if k == 0 { dr.body_rot() } else { Quat::IDENTITY }; }
    }
    if let Some(p) = pit {
        if let (Ok(rt), Ok(bt)) = (q.tf.get(r.roots[v]).map(|t| *t), q.tf.get(r.bodies[v]).map(|t| *t)) {
            if let Ok(mut tf) = q.tf.get_mut(p.root) { *tf = rt.mul_transform(bt).mul_transform(p.local); }
        }
    }
    if let Some(sc) = r.shadow_cam {
        let sun = Vec3::from(bake::LIGHTDIR).normalize();
        let centre = q.tf.get(r.roots[0]).map(|t| t.translation).unwrap_or(Vec3::ZERO);
        if let Ok(mut tf) = q.tf.get_mut(sc) { *tf = Transform::from_translation(crate::shadow::eye(centre, sun)).looking_at(centre, Vec3::Y); }
        let mut contacts: Vec<Vec3> = Vec::new();
        if std::env::var_os("RV_NOCONTACT").is_none() {
            for (_, car, _, at, _) in &r.wheels {
                if let Some(root) = r.roots.get(*car) { if let Ok(t) = q.tf.get(*root) { contacts.push(t.translation + t.rotation * Vec3::new(at.x, 0.0, at.z)); } }
            }
        }
        if let Some(h) = &r.shadow_info { if let Some(mut img) = q.images.get_mut(h) { img.data = Some(crate::shadow::info_bytes(crate::shadow::light_matrix(centre, sun), &contacts)); } }
    }
    let mut pit_place = None;
    static FOCUS_LOG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *FOCUS_LOG.get_or_init(|| std::env::var_os("RV_FOCUS_LOG").is_some()) {
        let rt = q.tf.get(r.roots[v]).map(|t| t.translation).unwrap_or(Vec3::NAN);
        eprintln!("rv_focus: t {:.3} focus {} slot {} pit {:?} cam ({:.2}, {:.2}) root ({:.2}, {:.2})", q.time.elapsed_secs_f64(), dr.focus, v, pit_ix, dr.cam.x, dr.cam.z, rt.x, -rt.z);
    }
    if let Some(cam) = r.cam {
        let c = camera::looked(Rig::camera(dr, view, ground.map(|g| g as &dyn live::Ground)), view, look, &dr.cam);
        if let Ok(mut tf) = q.tf.get_mut(cam) {
            *tf = Transform::from_translation(c.eye).looking_at(c.target, c.up);
            if view == View::Cockpit { if let Some((rot, lean)) = q.head.eye_offset() { let r0 = tf.rotation; tf.translation += r0 * lean; tf.rotation = r0 * rot; } }
            if let Some(v) = std::env::var("RV_DEBUG_CAM").ok().map(|s| s.split(',').filter_map(|x| x.parse::<f32>().ok()).collect::<Vec<_>>()).filter(|v| v.len() == 6) {
                let (rot, e0) = (tf.rotation, tf.translation);
                *tf = Transform::from_translation(e0 + rot * Vec3::new(v[0], v[1], v[2])).looking_at(e0 + rot * Vec3::new(v[3], v[4], v[5]), c.up);
            }
        }
        let (fov, rows) = if view == View::Cockpit { q.band_view.view_ref(c.fov_y, camera::cockpit_aspect()) } else { q.band_view.view(c.fov_y) };
        if let Ok(mut proj) = q.proj.get_mut(cam) { *proj = Projection::Perspective(PerspectiveProjection { fov, near: c.near, far: camera::FAR, ..default() }); }
        if let Ok(mut camc) = q.cams.get_mut(cam) {
            let want = rows.map(|(y0, n)| (UVec2::new(0, y0), UVec2::new(q.band_view.w, n)));
            if camc.viewport.as_ref().map(|v| (v.physical_position, v.physical_size)) != want {
                camc.viewport = want.map(|(p, s)| bevy::camera::Viewport { physical_position: p, physical_size: s, ..default() });
            }
        }
        let eye = q.tf.get(cam).map(|t| *t).ok();
        let (ww, wh) = (q.hud.canvas.w as f32, q.hud.canvas.h as f32);
        pit_place = pit_board(dr.pitin.filter(|_| !sf.hud.replay), eye, fov, rows.map_or((0.0, wh), |(y0, n)| (y0 as f32, n as f32)), ww);
    }
    for (e, sh) in pit.iter().flat_map(|p| &p.levers) { if let Ok(mut tf) = q.tf.get_mut(*e) { *tf = Transform::from_matrix(sh.matrix(dr.lever.0, dr.lever.1)); } }
    if let Some((p, (_, axis))) = pit.and_then(|p| p.steer_node.map(|s| (p, s))) {
        let wheel = crate::interior::wheel_angle(forced_steer().unwrap_or(dr.steer_in));
        let mut turn = [(Vec3::ZERO, Quat::IDENTITY); 2];
        for (e, sl) in &p.sleeves {
            let Ok(m3) = q.mesh3d.get(*e) else { continue };
            let (pos, nrm) = if sl.bent { let (ps, n, rot) = sl.pose_arm(wheel, axis, p.sw_center); turn[(sl.side < 0.0) as usize] = (sl.fc, rot); (ps, n) } else { sl.pose(wheel, axis, p.sw_center) };
            set_pos_nrm(&mut q.meshes, &m3.0, pos, nrm);
        }
        for (e, part, split) in &p.hands {
            let Ok(m3) = q.mesh3d.get(*e) else { continue };
            let (mut pos, mut nrm) = (Vec::with_capacity(part.pos.len()), Vec::with_capacity(part.pos.len()));
            for (i, (p, n)) in part.pos.iter().zip(&part.nrm).enumerate() {
                let (fc, rot) = turn[(i >= *split) as usize];
                pos.push((fc + rot * (Vec3::from(*p) - fc)).to_array());
                nrm.push((rot * Vec3::from(*n)).to_array());
            }
            set_pos_nrm(&mut q.meshes, &m3.0, pos, nrm);
        }
    }
    q.pace.0 = 0.9 * q.pace.0 + 0.1 * q.time.delta_secs();
    q.pace.1 = q.pace.1.wrapping_add(1);
    let low = q.level.low;
    let frame = q.pace.1;
    static NOMIR: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let no_mirror = *NOMIR.get_or_init(|| std::env::var_os("RV_NOMIRROR").is_some());
    for (i, (e, side)) in r.mirror_cams.iter().enumerate() {
        let c = camera::mirror(&dr.cam, *side, camera::seat());
        if let Ok(mut tf) = q.tf.get_mut(*e) { *tf = Transform::from_translation(c.eye).looking_at(c.target, c.up); }
        if let Ok(mut cam) = q.cams.get_mut(*e) { cam.is_active = inside && !no_mirror && crate::mirrordetail::refreshes(low, frame, i); }
    }
    if let Some(bm) = q.band_mirror.as_ref() { let c = bm.cam; if let Ok(mut tf) = q.tf.get_mut(c) { *tf = crate::band::mirror_pose(&dr.you); }
        if let Ok(mut cam) = q.cams.get_mut(c) { cam.is_active = crate::mirrordetail::refreshes(low, frame, 0); }
        if mirror_log() { log_band_projection(&q, c, r, cam_active(&q, c)); } }
    static CULL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *CULL.get_or_init(|| std::env::var("RV_MIRROR_CULL").map_or(true, |v| v != "0")) {
        let me = q.tf.get(r.roots[v]).map(|t| t.translation).unwrap_or(Vec3::ZERO);
        if q.far.len() < r.roots.len() { q.far.resize(r.roots.len(), false); }
        for k in 1..r.roots.len() {
            let Ok(t) = q.tf.get(r.roots[k]) else { continue };
            let far = t.translation.distance_squared(me) > MIRROR_CAR_REACH * MIRROR_CAR_REACH;
            if far == q.far[k] { continue }
            q.far[k] = far;
            let layers = if far { RenderLayers::from_layers(&[LAYER_CAR, LAYER_SHADOW]) } else { RenderLayers::from_layers(&[LAYER_CAR, LAYER_SHADOW, LAYER_CAR_MIRROR]) };
            for (_, e) in r.car_parts.iter().filter(|(c, _)| *c == k) { if let Ok(mut l) = q.layers.get_mut(*e) { *l = layers.clone(); } }
        }
    }
    for (k, e) in &r.body_hide {
        let far = q.far.get(*k).copied().unwrap_or(false);
        let mut l = vec![LAYER_SHADOW];
        if !(inside && *k == v) { l.push(LAYER_CAR); }
        if !far { l.push(LAYER_CAR_MIRROR); }
        let want = RenderLayers::from_layers(&l);
        if let Ok(mut cur) = q.layers.get_mut(*e) { if *cur != want { *cur = want; } }
    }
    let mut hud = sf.hud.clone();
    hud.pitin = pit_place;
    hud.smoke = q.hud.smoke;
    hud.drivers = q.hud.drivers.clone();
    hud.fps = q.hud.fps.text();
    hud.gpu_warn = q.hud.gpu.lines();
    hud.label = q.hud.label.clone(); hud.label_rgb = q.hud.label_rgb; hud.you = q.hud.you.clone();
    if let Some(p) = &sf.hud.people {
        let f = |c: (u8, u8, u8)| (c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0);
        hud.driver_rgb = vec![None; hud.drivers.len()];
        for (i, n, c) in &p.drivers {
            if let Some(d) = hud.drivers.get_mut(*i) { if !n.trim().is_empty() { *d = n.clone(); } }
            if let Some(r) = hud.driver_rgb.get_mut(*i) { *r = c.map(f); }
        }
        if let Some(m) = p.mine { hud.label_rgb = Some(f(m)); }
    }
    static FORCE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    hud.meatball = hud.meatball || *FORCE.get_or_init(|| std::env::var_os("RV_FLAG_MEATBALL").is_some());
    let q_hud = &mut *q.hud;
    if let Some(b) = q_hud.band.as_mut().filter(|_| hud.band) {
        crate::band::tick(b, &mut hud, &q_hud.font, &mut q_hud.canvas, &q_hud.image, &mut q_hud.last, &mut q.images);
    } else {
        q_hud.banner.step(hud.lapdist, hud.lap_len, hud.t);
        hud.seg_name = hud.seg_name.take().or_else(|| crate::sections::forced()).or_else(|| q_hud.banner.showing(hud.t).map(str::to_string));
        if q_hud.last.as_ref() != Some(&hud) {
            crate::hud::draw(&mut q_hud.canvas, &q_hud.font, &hud);
            if let Some(mut img) = q.images.get_mut(&q_hud.image) { img.data = Some(q_hud.canvas.rgba8()); }
            q_hud.last = Some(hud);
        }
    }
}

fn set_pos_nrm(meshes: &mut Assets<Mesh>, h: &Handle<Mesh>, pos: Vec<[f32; 3]>, nrm: Vec<[f32; 3]>) {
    use bevy::mesh::VertexAttributeValues::Float32x3;
    if let Some(m) = meshes.get(h) {
        if matches!(m.attribute(Mesh::ATTRIBUTE_POSITION), Some(Float32x3(p)) if crate::sprites::same_bits(p, &pos)) && matches!(m.attribute(Mesh::ATTRIBUTE_NORMAL), Some(Float32x3(n)) if crate::sprites::same_bits(n, &nrm)) { return; }
    }
    if let Some(mut mesh) = meshes.get_mut(h) { mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos); mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm); }
}

pub fn team_wheel_top(name: &str) -> bool {
    let n = name.to_lowercase();
    !n.is_empty() && std::env::var("RV_TEAM_WHEEL_TOP").unwrap_or_else(|_| "brm".into()).to_lowercase().contains(&n)
}

fn forced_steer() -> Option<f64> { static F: std::sync::OnceLock<Option<f64>> = std::sync::OnceLock::new(); *F.get_or_init(|| std::env::var("RV_FORCE_STEER").ok().and_then(|v| v.parse().ok())) }

fn pit_board(at: Option<[f64; 3]>, cam: Option<Transform>, fov_y: f32, (vy0, vh): (f32, f32), ww: f32) -> Option<(i32, i32, i32)> {
    let place = at.zip(cam).and_then(|(a, tf)| {
        let p = Vec3::new(a[0] as f32, a[1] as f32, -(a[2] as f32));
        let v = tf.rotation.inverse() * (p - tf.translation);
        let depth = -v.z;
        if depth <= 0.5 { return None; }
        let t = (fov_y / 2.0).tan();
        let (nx, ny) = (v.x / (depth * t * ww / vh), v.y / (depth * t));
        if nx.abs() > 1.2 || ny.abs() > 1.2 { return None; }
        let d = (p - Vec3::Y * 1.6).distance(tf.translation);
        crate::hud::pit_in_width(d, ww).map(|bw| (((nx + 1.0) / 2.0 * ww).round() as i32, (vy0 + (1.0 - ny) / 2.0 * vh).round() as i32, bw.round() as i32))
    });
    if pitin_dbg() { eprintln!("racer_view: [pitin] at {at:?} eye {:?} -> {place:?}", cam.map(|t| t.translation)); }
    place
}

fn pitin_dbg() -> bool { static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); std::env::var("JM_PITIN").is_ok_and(|v| v == "force") && N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 6 }

fn loose_drawn() -> bool { static F: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *F.get_or_init(|| std::env::var("RV_LOOSE_WHEELS").map_or(true, |v| v != "0")) }

fn apply_wheels(dr: &Drawn, q: &mut SceneQ) {
    for (e, car, front, at, wk) in q.rigging.wheels.clone() {
        let spin = if car == 0 { dr.spin } else { q.rigging.pose_ix.get(car).and_then(|&i| dr.ai.get(i)).map_or(0.0, |a| a.1) };
        let steer = if car == 0 && front { dr.wheel_steer_rot() } else { Quat::IDENTITY };
        let gone = car == 0 && dr.wheels_off.get(wk).copied().unwrap_or(false);
        let flying = if gone && loose_drawn() { dr.loose.iter().find(|l| l.0 == wk) } else { None };
        if let Ok(mut tf) = q.tf.get_mut(e) {
            if let Some(&(_, p, sp)) = flying {
                let inv = dr.car_rot().inverse();
                tf.translation = inv * (Vec3::new(p[0] as f32, p[1] as f32, -(p[2] as f32)) - Vec3::new(dr.you.x as f32, dr.you.y as f32, -(dr.you.z as f32)));
                tf.rotation = inv * Quat::from_rotation_z(sp as f32); tf.scale = Vec3::ONE;
            } else { tf.translation = at; tf.rotation = steer * Quat::from_rotation_z(spin); tf.scale = if gone { Vec3::ZERO } else { Vec3::ONE }; }
        }
    }
}

fn drawn_at(d: &Loaded, fi: usize) -> Result<(SceneFrame, Drawn), String> {
    let mut rig = Rig::new();
    for f in &d.trace[..fi.saturating_sub(120).min(d.trace.len())] { if let Some(r) = f.get("you.rpm") { rig.peak_rpm = rig.peak_rpm.max(r); } }
    let g = d.ground.as_ref().map(|g| g as &dyn live::Ground);
    let lo = fi.saturating_sub(120);
    let dt = |i: usize| match (d.trace[i].get("s.t"), d.trace[i.saturating_sub(1)].get("s.t")) { (Some(a), Some(b)) if a > b => a - b, _ => live::SIM_DT };
    let mut out = None;
    let mut flags = crate::flags::FlagTracker::new();
    for f in &d.trace[..lo] { if let Ok(w) = racer_sim::world::World::from_frame(f) { flags.feed(&w, true); } }
    for i in lo..=fi {
        let w = racer_sim::world::World::from_frame(&d.trace[i])?;
        flags.feed(&w, true);
        let dr = rig.update(&w, dt(i), g);
        if i == fi { let mut sf = frames::scene_from_world(&w); flags.apply(&w, &mut sf.hud, true); for (t, what) in &flags.log { eprintln!("racer_view: flags: t={t:.2} {what}"); } eprintln!("racer_view: flags at t={:.2}: cloth {}", w.you.t, sf.hud.flag); out = Some((sf, dr)); }
    }
    out.ok_or_else(|| "empty trace".to_string())
}

fn slow_frame_hook() -> Option<(f64, f64, f64)> {
    let v: Vec<f64> = std::env::var("RV_SLOWFRAME").ok()?.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    (v.len() == 3).then(|| (v[0], v[1], v[2]))
}

fn mirror_level(real: Res<Time<Real>>, mut lv: ResMut<MirrorLevel>) {
    use crate::mirrordetail::MirrorDetail;
    let t = real.elapsed_secs_f64();
    if let Some((ms, a, b)) = lv.slow { if t >= a && t < b { std::thread::sleep(std::time::Duration::from_secs_f64(ms / 1000.0)); } }
    if lv.mode != MirrorDetail::Auto { return; }
    let low = lv.auto.frame(real.delta_secs_f64());
    if low != lv.low { eprintln!("racer: mirror detail {} at {:.1} s", if low { "Low (frames slow)" } else { "Full (frames recovered)" }, t); lv.low = low; }
}

fn band_visibility(live: NonSend<LiveSession>, mut parts: Query<&mut Visibility, With<crate::band::BandPart>>, bm: Option<Res<crate::band::BandMirror>>, mut cams: Query<&mut Camera>, mut bv: ResMut<BandView>) {
    if bv.shown != live.band_on { bv.shown = live.band_on; }
    let v = if live.band_on { Visibility::Inherited } else { Visibility::Hidden };
    for mut p in &mut parts { if *p != v { *p = v; } }
    if let Some(bm) = bm { if let Ok(mut c) = cams.get_mut(bm.cam) { if c.is_active != live.band_on { c.is_active = live.band_on; } } }
}

fn fps_update(keys: Res<ButtonInput<KeyCode>>, real: Res<Time<Real>>, mut hud: ResMut<HudLayer>) {
    hud.fps.key(!band_key_f() && keys.pressed(KeyCode::KeyF));
    hud.fps.frame(real.delta_secs_f64());
}

#[derive(Resource)]
struct GpuWatchOn(bool);

#[allow(clippy::too_many_arguments)]
fn gpu_watch(on: Res<GpuWatchOn>, info: Option<Res<bevy::render::renderer::RenderAdapterInfo>>, real: Res<Time<Real>>, keys: Res<ButtonInput<KeyCode>>,
             wins: Query<&Window, With<bevy::window::PrimaryWindow>>, mut occl: MessageReader<bevy::window::WindowOccluded>, mut covered: Local<bool>,
             mut started: Local<bool>, live: Option<NonSend<LiveSession>>, mut hud: ResMut<HudLayer>) {
    if !*started {
        let Some(info) = info else { return };
        *started = true;
        let name = std::env::var("RACER_GPU_RENDERER").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| info.name.clone());
        let cpu = format!("{:?}", info.device_type) == "Cpu";
        hud.gpu = crate::gpuwarn::GpuWatch::new(&name, cpu);
        eprintln!("racer: renderer: {name} ({:?}, {:?}, driver {} {}){}", info.backend, info.device_type, info.driver, info.driver_info,
                  if hud.gpu.software { ": a software renderer (the CPU draws the game)" } else { "" });
    }
    for m in occl.read() { *covered = m.occluded; }
    if !on.0 { return; }
    if keys.just_pressed(KeyCode::KeyX) && hud.gpu.cause.is_some() { hud.gpu.dismiss(); eprintln!("racer: graphics warning closed"); }
    let shown = wins.single().is_ok_and(|w| w.focused && w.visible) && !*covered;
    let paused = live.as_ref().is_some_and(|l| l.hold || l.paused);
    if let Some(c) = hud.gpu.frame(real.delta_secs_f64(), shown && !paused) {
        eprintln!("racer: graphics warning: {} (renderer {})", match c { crate::gpuwarn::Cause::Software => "a software renderer".to_string(), crate::gpuwarn::Cause::LowFps(f) => format!("{f:.1} frames per second for {:.0} s", crate::gpuwarn::LOW_SECS) }, hud.gpu.renderer);
    }
}

fn head_update(keys: Res<ButtonInput<KeyCode>>, mut head: ResMut<crate::headtrack::HeadTrack>) {
    if head.cfg.on { head.read(); if keys.just_pressed(KeyCode::KeyH) { head.recentre(); } }
}

pub struct LiveSession {
    pub band_on: bool,
    pub map_zoom: u8,
    pub hold: bool,
    pub hot_prev: [bool; 5],
    pub source: Box<dyn WorldSource>,
    pub rig: Rig,
    pub input: InputState,
    pub keys: Keys,
    pub joy: Option<crate::joydev::JoyDev>,
    pub view: View,
    pub race_view: Option<View>,
    pub frame: Option<(SceneFrame, Drawn)>,
    pub prev: Option<Drawn>,
    pub interpolate: bool,
    pub paused: bool,
    pub ticks: u64,
    pub started: Option<std::time::Instant>,
    pub last_input: PlayerInput,
    pub damage_hold: (f64, f64),
    pub flags: crate::flags::FlagTracker,
    pub stalls: Vec<racer_sim::world::StallMark>,
}

pub const MEATBALL_MIN: f64 = 0.01;
pub const MEATBALL_HOLD_S: f64 = 8.0;

pub fn meatball_shown(hold: &mut (f64, f64), damage: f64, t: f64, session_flag: bool) -> bool {
    if t < hold.1 - 60.0 { *hold = (0.0, f64::NEG_INFINITY); }
    if damage > hold.0 + 1e-6 && damage >= MEATBALL_MIN { hold.1 = t + MEATBALL_HOLD_S; }
    hold.0 = damage;
    session_flag || t < hold.1
}

fn band_key_f() -> bool {
    static BANDF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *BANDF.get_or_init(|| std::env::var("RV_BAND_KEY_F").is_ok_and(|v| v != "0"))
}

fn key_of(k: KeyCode) -> Option<Key> {
    Some(match k {
        KeyCode::ArrowLeft => Key::Left, KeyCode::ArrowRight => Key::Right, KeyCode::ArrowUp => Key::Up, KeyCode::ArrowDown => Key::Down,
        KeyCode::KeyW => Key::W, KeyCode::KeyS => Key::S, KeyCode::KeyA => Key::A, KeyCode::KeyD => Key::D, KeyCode::KeyC => Key::C,
        KeyCode::KeyE => Key::E, KeyCode::KeyQ => Key::Q, KeyCode::KeyV => Key::V, KeyCode::KeyG => Key::G, KeyCode::KeyR => Key::R,
        KeyCode::ShiftLeft | KeyCode::ShiftRight => Key::Shift, KeyCode::ControlLeft | KeyCode::ControlRight => Key::Ctrl,
        KeyCode::Comma => Key::Comma, KeyCode::Period => Key::Period, KeyCode::KeyT => Key::T, KeyCode::Enter | KeyCode::NumpadEnter => Key::Enter,
        KeyCode::Tab => Key::Tab, KeyCode::KeyN => Key::N, KeyCode::KeyL => Key::L, KeyCode::KeyI => Key::I, KeyCode::Escape => Key::Esc,
        KeyCode::KeyB => Key::B, KeyCode::KeyZ => Key::Z, KeyCode::KeyP => Key::P, KeyCode::Pause => Key::Pause, KeyCode::Space => Key::Space,
        KeyCode::KeyF if band_key_f() => Key::B,
        _ => return None,
    })
}
const ALL_KEYCODES: [KeyCode; 34] = [KeyCode::ArrowLeft, KeyCode::ArrowRight, KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyD,
    KeyCode::KeyC, KeyCode::KeyE, KeyCode::KeyQ, KeyCode::KeyV, KeyCode::KeyG, KeyCode::KeyR, KeyCode::ShiftLeft, KeyCode::ShiftRight, KeyCode::ControlLeft, KeyCode::ControlRight,
    KeyCode::Comma, KeyCode::Period, KeyCode::KeyT, KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Tab, KeyCode::KeyN, KeyCode::KeyL, KeyCode::KeyI, KeyCode::Escape,
    KeyCode::KeyB, KeyCode::KeyZ, KeyCode::KeyP, KeyCode::Pause, KeyCode::KeyF, KeyCode::Space];

fn live_tick(mut live: NonSendMut<LiveSession>, mut skid: ResMut<Skid>, data: Res<Data>, keys: Res<ButtonInput<KeyCode>>, windows: Query<&Window>, mut exit: MessageWriter<AppExit>) {
    let live = &mut *live;
    if live.paused { return; }
    live.started.get_or_insert_with(std::time::Instant::now);
    for k in ALL_KEYCODES { if let Some(kk) = key_of(k) { live.keys.set(kk, keys.pressed(k)); } }
    for (a, b, k) in [(KeyCode::ShiftLeft, KeyCode::ShiftRight, Key::Shift), (KeyCode::ControlLeft, KeyCode::ControlRight, Key::Ctrl)] { live.keys.set(k, keys.pressed(a) || keys.pressed(b)); }
    live.source.keys(&live.keys);
    if live.source.quit() { exit.write(AppExit::Success); }
    { let now = crate::input::hot_keys(&live.keys); for i in 0..5 { if now[i] && !live.hot_prev[i] { live.source.hot_key(crate::input::HOT_KEYS[i]); } } live.hot_prev = now; }
    let mouse = windows.iter().next().and_then(|w| w.cursor_position().map(|p| (p.x as f64, w.width() as f64)));
    let dev: Option<DeviceFrame> = live.joy.as_mut().map(|j| j.poll());
    let replay_keys = live.source.replay_heading().is_some().then(|| { let mut k = live.keys.clone(); k.set(Key::Comma, false); k.set(Key::Period, false); k });
    let mut inp = live.input.read(live::SIM_DT, replay_keys.as_ref().unwrap_or(&live.keys), dev.as_ref(), mouse);
    { let el = live.started.map_or(0.0, |s| s.elapsed().as_secs_f64());
      if test_hook("RACER_PAUSE_AT", el) { inp.toggle_pause = true; }
      if test_hook("RACER_RESTART_AT", el) { inp.restart = true; } }
    { let rep = live.source.replay_heading().is_some(); let v0 = live.view;
      live.view = camera::view_step(live.view, &mut live.race_view, rep, inp.toggle_view);
      if rep && live.view != v0 { eprintln!("racer: replay camera: {}", camera::replay_cam_label(live.view)); } }
    if inp.toggle_band { live.band_on = !live.band_on; eprintln!("racer: control band {}", if live.band_on { "on" } else { "off" }); }
    if inp.cycle_map { live.map_zoom = (live.map_zoom + 1) % 3; eprintln!("racer: map zoom: {}", ["whole track", "medium", "close up"][live.map_zoom as usize]); }
    if inp.toggle_pause && live.source.can_pause() { live.hold = !live.hold; eprintln!("racer: {}", if live.hold { "paused" } else { "resumed" }); }
    if live.hold {
        live.source.hold_tick();
        let z = live.map_zoom;
        if let Some((sf, _)) = live.frame.as_mut() { sf.hud.map_zoom = z; sf.hud.notice = Some("PAUSED: pause again to continue".into()); }
        live.last_input = inp;
        return;
    }
    live.rig.focus = live.source.focus_drive();
    let w = live.source.step(&inp);
    if w.view.stalls != live.stalls { live.stalls = w.view.stalls.clone(); }
    let mut sf = frames::scene_from_world(w);
    if let Some(f) = live.rig.focus.filter(|_| w.view.focus >= 1) {
        (sf.speed_kmh, sf.rpm, sf.gear) = (f.v * 3.6, f.rpm, f.gear);
        (sf.hud.kmh, sf.hud.rpm, sf.hud.gear) = (f.v * 3.6, f.rpm, f.gear);
        sf.hud.manual = !f.auto;
        sf.hud.tyre = None;
        if f.engine_c.is_some() { sf.hud.engine_c = f.engine_c; }
    }
    sf.hud.map_zoom = live.map_zoom;
    sf.hud.band_hidden = !live.band_on;
    if !w.view.pit_flow { sf.hud.meatball = meatball_shown(&mut live.damage_hold, sf.damage, sf.t, sf.hud.meatball); }
    if sf.hud.pad && sf.damage < MEATBALL_MIN { sf.hud.meatball = false; live.damage_hold.1 = f64::NEG_INFINITY; }
    { let est = w.view.slide.is_empty(); live.flags.feed(w, est); live.flags.apply(w, &mut sf.hud, est); }
    let mut dr = live.rig.update(w, live::SIM_DT, data.0.ground.as_ref().map(|g| g as &dyn live::Ground));
    dr.rep_heading = live.source.replay_heading();
    sf.hud.replay = dr.rep_heading.is_some();
    lay_marks(&mut skid.layer, &sf, data.0.ground.as_ref());
    live.prev = live.frame.take().map(|f| f.1);
    live.frame = Some((sf, dr));
    { let n = live.source.notes(); if let Some((sf, _)) = live.frame.as_mut() { sf.hud.steady = n.steady; sf.hud.notice = n.brief; sf.hud.instant = n.instant; } }
    { let p = live.source.people(); if let Some((sf, _)) = live.frame.as_mut() { sf.hud.people = p; } }
    live.last_input = inp;
    live.ticks += 1;
}

fn pit_stalls(live: NonSend<LiveSession>, data: Res<Data>, hud: Option<Res<HudLayer>>, mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>,
              mut mats: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, mut st: Local<(Vec<racer_sim::world::StallMark>, Vec<Entity>)>) {
    if live.stalls == st.0 { return; }
    for e in st.1.drain(..) { commands.entity(e).despawn(); }
    st.0 = live.stalls.clone();
    if st.0.is_empty() { return; }
    let (you, you_rgb) = hud.as_ref().map_or((String::new(), None), |h| (h.you.clone(), h.label_rgb));
    let font = crate::hud::Font::load32();
    let ground = data.0.ground.as_ref().map(|g| g as &dyn live::Ground);
    let paint = mats.add(StandardMaterial { base_color: Color::WHITE, unlit: true, cull_mode: None, double_sided: true, ..default() });
    let marks = st.0.clone();
    for m in &marks {
        let (name, rgb) = crate::pitbox::who(m, &you, you_rgb);
        for piece in crate::pitbox::pieces(m, &name, rgb, &font, ground) {
            let mat = match piece.tex {
                None => paint.clone(),
                Some((w, h, px)) => {
                    let (data, levels) = texture_mips(&crate::mip::Rgba { w, h, px });
                    let mut img = image_from_mips(w, h, 1, data, levels);
                    img.texture_descriptor.format = TextureFormat::Rgba8UnormSrgb;
                    mats.add(StandardMaterial { base_color_texture: Some(images.add(img)), unlit: true, ..default() })
                }
            };
            st.1.push(commands.spawn((Mesh3d(meshes.add(part_mesh(&piece.part))), MeshMaterial3d(mat), Transform::default())).id());
        }
        eprintln!("racer_view: pit stall of car {}{} ({name}) painted at ({:.1}, {:.1})", m.id, if m.mine { " (you)" } else { "" }, m.c[0], m.c[2]);
    }
}

fn test_hook(name: &'static str, elapsed: f64) -> bool {
    use std::sync::{Mutex, OnceLock};
    static H: OnceLock<Mutex<Vec<(&'static str, Vec<f64>)>>> = OnceLock::new();
    let m = H.get_or_init(|| Mutex::new(Vec::new()));
    let Ok(mut v) = m.lock() else { return false };
    if !v.iter().any(|e| e.0 == name) {
        let mut t: Vec<f64> = std::env::var(name).unwrap_or_default().split(',').filter_map(|x| x.trim().parse().ok()).collect();
        t.sort_by(|a, b| b.total_cmp(a));
        v.push((name, t));
    }
    let e = v.iter_mut().find(|e| e.0 == name).unwrap();
    if e.1.last().is_some_and(|t| *t <= elapsed) { e.1.pop(); true } else { false }
}

fn present_live(live: NonSend<LiveSession>, data: Res<Data>, fixed: Res<Time<Fixed>>, mut look: Local<camera::Look>, mut q: SceneQ) {
    let want = camera::Look::wanted(live.last_input.look, live.last_input.look_back, live.view);
    look.step(want, q.time.delta_secs());
    if let Some((sf, dr)) = &live.frame {
        let shown = match (&live.prev, live.interpolate && !live.paused) { (Some(p), true) => dr.extrapolated(p, fixed.overstep_fraction() as f64), _ => dr.clone() };
        apply(sf, &shown, live.view, *look, data.0.ground.as_ref(), &mut q);
        apply_wheels(&shown, &mut q);
    }
}

#[allow(clippy::too_many_arguments)]
fn shots(
    mut commands: Commands, data: Res<Data>, target: Res<Target>, mut st: ResMut<ShotState>, mut exit: MessageWriter<AppExit>, real: Res<Time<Real>>,
    mut q: SceneQ, live: Option<NonSendMut<LiveSession>>, mut skid: ResMut<Skid>,
) {
    let d = &data.0;
    if d.cfg.shots.is_empty() { return; }
    let started = *st.started.get_or_insert_with(std::time::Instant::now);
    if st.idx >= d.cfg.shots.len() {
        if let Some(l) = &live {
            let wall = l.started.map_or(0.0, |s| s.elapsed().as_secs_f64());
            eprintln!("racer_view: live: {} fixed ticks in {:.2} s of wall time ({:.1} ticks/s, sim rate {SIM_HZ})", l.ticks, wall, l.ticks as f64 / wall.max(1e-9));
        }
        exit.write(AppExit::Success);
        return;
    }
    let shot = d.cfg.shots[st.idx].clone();
    let (sf, dr, label) = if let Some(mut l) = live {
        let reached = l.frame.as_ref().is_some_and(|(sf, _)| sf.t >= shot.t - 0.5 * live::SIM_DT) || l.source.finished();
        if reached { l.paused = true; }
        l.view = shot.view;
        match &l.frame { Some((sf, dr)) if reached => (sf.clone(), dr.clone(), format!("live tick {}", l.ticks)), _ => return }
    } else {
        let Some(fi) = frames::nearest(&d.trace, shot.t) else { eprintln!("racer_view: empty trace"); exit.write(AppExit::error()); return };
        if st.cur.as_ref().map(|c| c.0) != Some(fi) {
            let from = match skid.upto { Some(u) if u < fi => u + 1, _ => { skid.layer.clear(); 0 } };
            for i in from..=fi { if let Ok(w) = racer_sim::world::World::from_frame(&d.trace[i]) { lay_marks(&mut skid.layer, &frames::scene_from_world_poses(&w), d.ground.as_ref()); } }
            skid.upto = Some(fi);
            match drawn_at(d, fi) { Ok((s, dr)) => st.cur = Some((fi, s, dr)), Err(e) => { eprintln!("racer_view: {e}"); exit.write(AppExit::error()); return } }
        }
        let c = st.cur.as_ref().unwrap();
        (c.1.clone(), c.2.clone(), format!("trace frame {}", c.0))
    };
    apply(&sf, &dr, shot.view, shot.look, d.ground.as_ref(), &mut q);
    apply_wheels(&dr, &mut q);
    st.frames += 1;
    if st.frames > 10 && st.frames <= 40 { st.frame_ms.push(real.delta_secs_f64() * 1000.0); }
    let path = d.cfg.out_dir.join(format!("{}.png", shot.name));
    let first_ready = st.idx > 0 || started.elapsed().as_secs_f32() > 6.0;
    let settle = if st.idx == 0 { 120 } else { 40 };
    if !first_ready { st.frames = st.frames.min(settle - 1); }
    if st.frames == settle && !st.requested {
        let _ = std::fs::create_dir_all(&d.cfg.out_dir);
        let _ = std::fs::remove_file(&path);
        commands.spawn(Screenshot::image(target.0.clone())).observe(save_to_disk(path.clone()));
        st.requested = true;
        let ms = &st.frame_ms;
        let (mean, max) = (ms.iter().sum::<f64>() / ms.len().max(1) as f64, ms.iter().cloned().fold(0.0, f64::max));
        let mut sorted = ms.clone(); sorted.sort_by(|a, b| a.partial_cmp(b).unwrap()); let (min, med) = (sorted.first().copied().unwrap_or(0.0), sorted.get(sorted.len() / 2).copied().unwrap_or(0.0));
        eprintln!("racer_view: shot {} t={:.3} ({label}) {:?} -> {}; frame time over frames 11-40: mean {:.1} ms, max {:.1} ms, min {:.1} ms, median {:.1} ms", shot.name, sf.t, shot.view, path.display(), mean, max, min, med);
        st.frame_ms.clear();
    }
    if st.requested && st.frames > settle {
        if path.is_file() { st.idx += 1; st.frames = 0; st.requested = false; st.wait = 0; st.cur = None; } else { st.wait += 1; if st.wait > 600 { eprintln!("racer_view: shot NOT written: {}", path.display()); exit.write(AppExit::error()); } }
    }
}

fn resume_live(mut live: NonSendMut<LiveSession>, st: Res<ShotState>) {
    if live.paused && st.frames == 0 && !st.requested { live.paused = false; }
}

#[cfg(test)]
mod range_tests {
    #[test]
    fn the_cell_range_is_measured_to_the_mesh_box() {
        let r = super::range(3000.0);
        assert!(r.use_aabb);
        assert_eq!(r.end_margin.end, 3000.0);
    }
}

#[cfg(test)]
mod window_tests {
    use super::*;
    fn cfg(full: bool, size: (u32, u32)) -> Config {
        Config { data_root: PathBuf::new(), track: "monza".into(), trace: PathBuf::new(), shots: vec![], out_dir: PathBuf::new(), size, objects: true, fullscreen: full, live: true, start: 0.0,
                 hud_smoke: false, no_interp: false, car: "Lotus".into(), nai: 0, cull: true, monitor: None, show_fps: false, mirror_detail: Default::default(), head: Default::default(), msaa: crate::gfx::DEFAULT_MSAA, label: String::new(), colour: None }
    }
    #[test]
    fn the_window_takes_the_launchers_size_and_full_screen() {
        let w = window_for(&cfg(false, (1280, 720)));
        assert_eq!((w.resolution.width() as u32, w.resolution.height() as u32), (1280, 720));
        assert!(matches!(w.mode, bevy::window::WindowMode::Windowed));
        let f = window_for(&cfg(true, (1920, 1080)));
        assert!(matches!(f.mode, bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Primary)));
        assert_eq!(w.title, "Sim Racing");
        let mut named = cfg(false, (1280, 720)); named.label = "Ann: Lotus".into();
        assert_eq!(window_for(&named).title, "Ann: Lotus", "PO 12-11: the window is titled with its player");
    }
    #[test]
    fn a_seat_s_monitor_names_the_full_screen_output() {
        use bevy::window::{MonitorSelection::*, WindowMode::*};
        assert!(matches!(window_mode(false, Some(1)), BorderlessFullscreen(Index(1))), "--monitor 1 is full screen on monitor 1");
        assert!(matches!(window_mode(true, Some(0)), BorderlessFullscreen(Index(0))));
        assert!(matches!(window_mode(true, None), BorderlessFullscreen(Primary)), "the default stays the primary monitor");
        assert!(matches!(window_mode(false, None), Windowed));
    }
    #[test]
    fn several_players_here_get_windows_never_full_screen() {
        use bevy::window::WindowMode::*;
        use iq_sgwplay::windows_here::{tiles_for, Tile};
        let mut c = cfg(true, (1280, 720));
        c.monitor = Some(1);
        c.label = "Ann: Lotus".into();
        let t = tiles_for(0, &[(1, 0)]);
        let w = window_for_tile(&c, Some(t[1].1));
        assert!(matches!(w.mode, Windowed), "{:?}", w.mode);
        assert!(w.decorations && w.resizable, "framed, resizable");
        assert!(!w.visible, "hidden until placed on its monitor");
        assert_eq!(w.title, "Ann: Lotus");
        assert_eq!(seat_window_rect(t[1].1, (1920, 0), (2560, 1440)), (1920 + 2560 - 1408, 144, 1408, 1152));
        assert_eq!(seat_window_rect(Tile::pair(0), (0, 0), (1920, 1080)), (0, 108, 1056, 864));
        let one = window_for_tile(&cfg(true, (1280, 720)), None);
        assert!(matches!(one.mode, BorderlessFullscreen(_)));
    }

    #[test]
    fn a_seat_window_starts_hidden_and_the_default_window_visible() {
        let mut cfg = cfg(false, (640, 360));
        cfg.monitor = Some(1);
        assert!(!window_for(&cfg).visible, "--monitor: hidden until placed on its monitor");
        cfg.monitor = None;
        assert!(window_for(&cfg).visible, "no --monitor: unchanged, visible");
    }
}

#[cfg(test)]
mod replay_cockpit_tests {
    use super::*;
    #[test]
    fn a_replay_has_a_cockpit_for_every_chassis_and_the_followed_car_gets_its_own() {
        let names = ["Eagle", "Lotus", "Ferrari", "Lotus", "BRM"];
        let mut asked = Vec::new();
        let (plan, pit_of) = plan_pits(&names, Some(PitKind::Team), true, |k| { asked.push(k); if names[k] == "Lotus" { PitKind::Lotus } else { PitKind::Team } });
        assert_eq!(asked, [1, 2, 4], "each chassis is built once");
        assert_eq!(plan, [(PitKind::Team, 0), (PitKind::Lotus, 1), (PitKind::Team, 2), (PitKind::Team, 4)]);
        assert_eq!(pit_of, [Some(0), Some(1), Some(2), Some(1), Some(3)], "the second Lotus shares the first one's cockpit");
        let (plan, pit_of) = plan_pits(&["Eagle", "Eagle", "Cooper"], Some(PitKind::Team), true, |_| PitKind::Team);
        assert_eq!((plan.len(), pit_of), (2, vec![Some(0), Some(0), Some(1)]));
        let (plan, pit_of) = plan_pits(&names, Some(PitKind::Team), false, |_| panic!("not asked"));
        assert_eq!((plan.len(), pit_of), (1, vec![Some(0), None, None, None, None]));
        assert_eq!((viewed_slot(&[], 5, 0), viewed_slot(&[], 5, 1), viewed_slot(&[], 5, 4)), (0, 1, 4));
        assert_eq!((viewed_slot(&[usize::MAX, 2, 0, 1], 4, 1), viewed_slot(&[usize::MAX, 2, 0, 1], 4, 3)), (2, 1));
        assert_eq!(viewed_slot(&[], 3, 7), 0, "a car with no body: your own");
    }
}

#[cfg(test)]
mod meatball_tests {
    use super::*;
    #[test]
    fn damage_shows_the_flag_for_eight_seconds() {
        let mut h = (0.0, f64::NEG_INFINITY);
        assert!(!meatball_shown(&mut h, 0.0, 1.0, false));
        assert!(!meatball_shown(&mut h, 0.005, 2.0, false));
        assert!(meatball_shown(&mut h, 0.3, 3.0, false));
        assert!(meatball_shown(&mut h, 0.3, 10.9, false));
        assert!(!meatball_shown(&mut h, 0.3, 11.1, false));
        assert!(meatball_shown(&mut h, 0.5, 12.0, false));
        assert!(meatball_shown(&mut h, 0.5, 30.0, true));
    }
}

#[cfg(test)]
mod esc_tests {
    use super::*;
    #[test]
    fn esc_ends_the_race_with_a_normal_exit() {
        let mut app = App::new();
        app.add_plugins(bevy::time::TimePlugin).init_resource::<ButtonInput<KeyCode>>().add_message::<AppExit>().add_systems(Update, esc_ends_race);
        app.update();
        assert!(app.should_exit().is_none(), "no exit without Esc");
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Enter);
        app.update();
        assert!(app.should_exit().is_none(), "Enter does not end the race");
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
        app.update();
        assert_eq!(app.should_exit(), Some(AppExit::Success), "Esc ends the race with a normal exit");
    }
    #[test]
    fn f11_toggles_the_race_window_between_full_screen_and_a_window() {
        use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>().add_systems(Update, f11_full_screen);
        let id = app.world_mut().spawn((Window { mode: WindowMode::Windowed, ..default() }, PrimaryWindow)).id();
        let mode = |app: &App| app.world().get::<Window>(id).unwrap().mode;
        app.update();
        assert!(matches!(mode(&app), WindowMode::Windowed), "no change without F11");
        for (k, want_full) in [(KeyCode::F11, true), (KeyCode::KeyF, true), (KeyCode::F11, false), (KeyCode::F11, true)] {
            {
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.release_all();
                keys.clear();
                keys.press(k);
            }
            app.update();
            let m = mode(&app);
            if want_full {
                assert!(matches!(m, WindowMode::BorderlessFullscreen(MonitorSelection::Current)), "{k:?}: full screen on the window's monitor, got {m:?}");
            } else {
                assert!(matches!(m, WindowMode::Windowed), "{k:?}: back to a window, got {m:?}");
            }
        }
        assert!(matches!(f11_window_mode(&WindowMode::BorderlessFullscreen(MonitorSelection::Primary)), WindowMode::Windowed));
    }
    #[test]
    fn the_lobby_s_screen_maps_to_bevy_s_monitor_by_position_then_connector_name() {
        use iq_sgwplay::screens::Monitor;
        let mon = |name: &str, x: i64, primary: bool| Monitor { name: name.into(), w: 1920, h: 1080, x, y: 0, primary };
        let lobby = vec![mon("DP-1", 1920, true), mon("HDMI-1", 0, false), mon("DP-2", 3840, false)];
        let bevy: Vec<(String, i32, i32)> = vec![("HDMI-A-1".into(), 0, 0), ("DP-1".into(), 1920, 0), ("DP-2".into(), 3840, 0)];
        assert_eq!(seat_monitor(&lobby, 0, &bevy), Some(1), "screen 0 is the primary DP-1, Bevy's index 1");
        assert_eq!(seat_monitor(&lobby, 1, &bevy), Some(0));
        assert_eq!(seat_monitor(&lobby, 2, &bevy), Some(2));
        let scaled: Vec<(String, i32, i32)> = vec![("DP-2".into(), 2560, 0), ("HDMI-A-1".into(), 0, 0), ("DP-1".into(), 1280, 0)];
        assert_eq!(seat_monitor(&lobby, 0, &scaled), Some(2));
        assert_eq!(seat_monitor(&lobby, 1, &scaled), Some(1));
        assert_eq!(seat_monitor(&lobby, 2, &scaled), Some(0));
        assert_eq!(seat_monitor(&[], 1, &scaled), Some(2));
        assert_eq!(seat_monitor(&[], 3, &scaled), None);
    }
}

fn mirror_log() -> bool { static F: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *F.get_or_init(|| std::env::var_os("RV_MIRROR_LOG").is_some()) }
fn cam_active(q: &SceneQ, c: Entity) -> bool { q.cams.get(c).is_ok_and(|c| c.is_active) }
fn log_band_projection(q: &SceneQ, cam: Entity, r: &Rigging, active: bool) {
    thread_local! { static HELD: std::cell::Cell<(f32, f32, f32)> = const { std::cell::Cell::new((f32::NAN, f32::NAN, 0.0)) }; static N: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
    if active {
        let Ok(t) = q.tf.get(cam) else { return };
        let inv = t.rotation.inverse();
        let mut best: Option<(f32, f32, f32)> = None;
        for e in r.roots.iter().skip(1) {
            let Ok(ct) = q.tf.get(*e) else { continue };
            let l = inv * (ct.translation - t.translation);
            let any = std::env::var("RV_MIRROR_LOG").is_ok_and(|v| v == "any");
            let d = if any { l.z.abs() } else { -l.z };
            if d > 3.0 && best.is_none_or(|b| d < b.2) { best = Some((l.x / d, l.y / d, d)); }
        }
        HELD.with(|h| h.set(best.unwrap_or((f32::NAN, f32::NAN, 0.0))));
    }
    let (x, y, d) = HELD.with(|h| h.get());
    let n = N.with(|n| { n.set(n.get() + 1); n.get() });
    eprintln!("RVM {n} active={} x={x:.5} y={y:.5} d={d:.2}", active as u8);
}

#[cfg(test)]
mod help_keys {
    use super::*;
    use crate::input::{hot_keys, Key as K, HOT_KEYS};
    use racer_launcher::help::{drive_lookup, lookup, DriveAct, DRIVE_HOT_KEYS, DRIVE_KEYS};

    fn named() -> Vec<(KeyCode, String)> {
        let letters = [KeyCode::KeyA, KeyCode::KeyB, KeyCode::KeyC, KeyCode::KeyD, KeyCode::KeyE, KeyCode::KeyF, KeyCode::KeyG, KeyCode::KeyH, KeyCode::KeyI,
            KeyCode::KeyJ, KeyCode::KeyK, KeyCode::KeyL, KeyCode::KeyM, KeyCode::KeyN, KeyCode::KeyO, KeyCode::KeyP, KeyCode::KeyQ, KeyCode::KeyR, KeyCode::KeyS,
            KeyCode::KeyT, KeyCode::KeyU, KeyCode::KeyV, KeyCode::KeyW, KeyCode::KeyX, KeyCode::KeyY, KeyCode::KeyZ];
        let mut v: Vec<(KeyCode, String)> = letters.iter().enumerate().map(|(i, k)| (*k, ((b'A' + i as u8) as char).to_string())).collect();
        let digits = [KeyCode::Digit0, KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];
        v.extend(digits.iter().enumerate().map(|(i, k)| (*k, i.to_string())));
        let fkeys = [KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4, KeyCode::F5, KeyCode::F6, KeyCode::F7, KeyCode::F8, KeyCode::F9, KeyCode::F10, KeyCode::F11, KeyCode::F12];
        v.extend(fkeys.iter().enumerate().map(|(i, k)| (*k, format!("F{}", i + 1))));
        for (k, n) in [(KeyCode::ArrowLeft, "Left"), (KeyCode::ArrowRight, "Right"), (KeyCode::ArrowUp, "Up"), (KeyCode::ArrowDown, "Down"), (KeyCode::Comma, ","),
            (KeyCode::Period, "."), (KeyCode::Enter, "Enter"), (KeyCode::NumpadEnter, "Enter"), (KeyCode::Tab, "Tab"), (KeyCode::Escape, "Esc"), (KeyCode::Pause, "Pause"),
            (KeyCode::Space, "Space"), (KeyCode::Home, "Home"), (KeyCode::End, "End"), (KeyCode::PageUp, "PageUp"), (KeyCode::PageDown, "PageDown"), (KeyCode::Delete, "Delete")] {
            v.push((k, n.to_string()));
        }
        v
    }

    fn window_act(k: KeyCode) -> Option<DriveAct> {
        Some(match k {
            KeyCode::Escape => DriveAct::Leave,
            KeyCode::F11 => DriveAct::FullScreen,
            KeyCode::KeyF if !band_key_f() => DriveAct::FrameRate,
            KeyCode::KeyX => DriveAct::CloseWarning,
            KeyCode::KeyH => DriveAct::Recentre,
            KeyCode::Space if ALL_KEYCODES.contains(&KeyCode::Space) => DriveAct::StartLights,
            _ => return None,
        })
    }

    fn input_acts(keys: &Keys) -> Vec<DriveAct> {
        let i = InputState::keyboard().read(1.0 / 60.0, keys, None, None);
        let mut v = vec![];
        let mut on = |b: bool, a: DriveAct| if b { v.push(a) };
        on(i.throttle > 0.0, DriveAct::Throttle);
        on(i.brake > 0.0, DriveAct::Brake);
        on(i.steer > 0.0, DriveAct::SteerLeft);
        on(i.steer < 0.0, DriveAct::SteerRight);
        on(i.clutch > 0.0, DriveAct::Clutch);
        on(i.shift_up, DriveAct::ShiftUp);
        on(i.shift_down, DriveAct::ShiftDown);
        on(i.look < 0.0, DriveAct::LookLeft);
        on(i.look > 0.0, DriveAct::LookRight);
        on(i.look_back, DriveAct::LookBack);
        on(i.toggle_view, DriveAct::View);
        on(i.toggle_auto, DriveAct::AutoGearbox);
        on(i.toggle_band, DriveAct::Band);
        on(i.cycle_map, DriveAct::MapZoom);
        on(i.toggle_ai, DriveAct::AiDriver);
        on(i.toggle_pause, DriveAct::Pause);
        on(i.restart, DriveAct::Restart);
        on(i.recover, DriveAct::Recover);
        on(i.end_practice, DriveAct::EndPractice);
        v
    }

    fn acts(k: KeyCode, shift: bool) -> Vec<DriveAct> {
        let mut keys = Keys::default();
        if let Some(kk) = key_of(k) { keys.set(kk, true); }
        if shift { keys.set(K::Shift, true); }
        let mut v = input_acts(&keys);
        if let Some(a) = window_act(k) { v.push(a); }
        v
    }

    #[test]
    fn the_race_windows_keys_are_what_the_help_lists() {
        let mut checked = 0;
        for (k, name) in named() {
            for shift in [false, true] {
                let chord = if shift { format!("Shift+{name}") } else { name.clone() };
                let got = acts(k, shift);
                let want: Vec<DriveAct> = drive_lookup(DRIVE_KEYS, &chord).into_iter().collect();
                assert_eq!(got, want, "race key {chord}: the window and the help's table differ");
                checked += 1;
            }
        }
        assert!(checked > 120, "{checked}");
        let code = |n: &str| named().into_iter().find(|(_, m)| m == n).map(|(k, _)| k).unwrap_or_else(|| panic!("{n}"));
        for (chords, act, what) in DRIVE_KEYS.iter() {
            for c in chords.iter() {
                let parts = iq_help_parts(c);
                let mut keys = Keys::default();
                let mut win = vec![];
                for p in &parts {
                    if p == "Shift" { keys.set(K::Shift, true); continue; }
                    let k = code(p);
                    if let Some(kk) = key_of(k) { keys.set(kk, true); }
                    if let Some(a) = window_act(k) { win.push(a); }
                }
                let mut got = input_acts(&keys);
                got.extend(win);
                assert!(got.contains(act), "{c} ({what}): {got:?}");
            }
        }
    }

    fn iq_help_parts(c: &str) -> Vec<String> {
        if c == ",+." { return vec![",".into(), ".".into()]; }
        c.split('+').map(String::from).collect()
    }

    #[test]
    fn the_telemetry_hot_keys_are_what_the_help_lists() {
        let mut checked = 0;
        for (k, name) in named() {
            for (m, mods) in [("", vec![]), ("Shift+", vec![K::Shift]), ("Ctrl+", vec![K::Ctrl])] {
                let mut keys = Keys::default().with(&mods);
                if let Some(kk) = key_of(k) { keys.set(kk, true); }
                let got: Vec<&str> = hot_keys(&keys).iter().zip(HOT_KEYS).filter(|(on, _)| **on).map(|(_, n)| n).collect();
                let want: Vec<&str> = lookup(DRIVE_HOT_KEYS, &format!("{m}{name}")).into_iter().collect();
                assert_eq!(got, want, "hot key {m}{name}");
                checked += 1;
            }
        }
        assert!(checked > 180);
    }
}
