// SPDX-License-Identifier: MPL-2.0

use crate::input::Human;
use crate::second_view::{SecondView, WantSecond};
use crate::MainCam;
use bevy::asset::RenderAssetUsages;
use bevy::camera::{visibility::RenderLayers, RenderTarget, ScalingMode};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::sprite_render::{AlphaMode2d, ColorMaterial, MeshMaterial2d};
use bevy::window::{Monitor, MonitorSelection, PrimaryMonitor, PrimaryWindow, WindowMode, WindowPosition, WindowRef};
use std::f32::consts::FRAC_PI_2;
use std::sync::atomic::{AtomicBool, Ordering};

pub const PANO_HALF: f32 = FRAC_PI_2;
pub const SLICES: usize = 5;
pub const EDGE_MIN: f32 = 0.2;
pub const K_MAX: f32 = 3.0;
pub const SHEAR_MAX: f32 = 15.0 * std::f32::consts::PI / 180.0;
pub const BEZEL_PX: f32 = 60.0;
const COL_PX: f32 = 8.0;
const ROWS: usize = 8;
const LAYER_MAIN: usize = 2;
const LAYER_SECOND: usize = 3;
pub const SECOND_TITLE: &str = "Ultimate: headset view, second monitor";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fov {
    Normal,
    Panorama,
    Two,
    PanoTwo,
}

impl Fov {
    pub const ALL: [Fov; 4] = [Fov::Normal, Fov::Panorama, Fov::Two, Fov::PanoTwo];
    pub fn key(self) -> &'static str {
        match self {
            Fov::Normal => "normal",
            Fov::Panorama => "panorama",
            Fov::Two => "two",
            Fov::PanoTwo => "pano_two",
        }
    }
    pub fn from_key(k: &str) -> Fov {
        Fov::ALL.into_iter().find(|f| f.key() == k).unwrap_or(Fov::Normal)
    }
    pub fn next(self) -> Fov {
        Fov::ALL[(Fov::ALL.iter().position(|&f| f == self).unwrap_or(0) + 1) % Fov::ALL.len()]
    }
    pub fn two_monitors(self) -> bool {
        matches!(self, Fov::Two | Fov::PanoTwo)
    }
}

pub fn effective(want: Fov, screens: usize, busy: bool) -> Fov {
    let two = screens >= 2 && !busy;
    match want {
        Fov::Two if !two => Fov::Normal,
        Fov::PanoTwo if !two => Fov::Panorama,
        f => f,
    }
}

pub fn fov_text(key: &str, screens: usize, busy: bool) -> String {
    let want = Fov::from_key(key);
    let why = if busy { "the second monitor shows the other player" } else { "only one monitor is connected" };
    let s = match want {
        Fov::Normal => "NORMAL: this monitor, as it was".to_string(),
        Fov::Panorama => "PANORAMA: about 180 degrees on this monitor, the sides compressed like the edge of your eye".into(),
        Fov::Two => "TWO MONITORS: twice the normal view's width (about 190 degrees) at its detail, the horizon running on across the bezels".into(),
        Fov::PanoTwo => "PANORAMA ON TWO MONITORS: about 180 degrees across both".into(),
    };
    let got = effective(want, screens, busy);
    let s = if got != want { format!("{s} ({why}: {} for now)", if got == Fov::Normal { "normal" } else { "panorama on this one" }) } else { s };
    format!("{s}  (headset view only)")
}

pub fn screens() -> usize {
    std::env::var("VU_SCREENS").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| crate::second_view::SCREENS.load(Ordering::Relaxed))
}

static BUSY: AtomicBool = AtomicBool::new(false);

pub fn second_busy() -> bool {
    BUSY.load(Ordering::Relaxed)
}

fn bezel_px() -> f32 {
    std::env::var("VU_BEZEL_PX").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(BEZEL_PX).max(0.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warp {
    pub f: f32,
    pub k: f32,
    pub half: f32,
}

fn reach(k: f32, half: f32) -> f32 {
    k * (half / k).sin()
}

impl Warp {
    pub fn x_of(&self, theta: f32) -> f32 {
        self.f * self.k * (theta / self.k).sin()
    }
    pub fn theta_of(&self, x: f32) -> f32 {
        self.k * (x / (self.f * self.k)).clamp(-1.0, 1.0).asin()
    }
    pub fn slope(&self, theta: f32) -> f32 {
        self.f * (theta / self.k).cos()
    }
    pub fn fit(half_w: f32, h: f32, vfov_deg: f32, half: f32) -> Warp {
        let f_nat = (h * 0.5) / (vfov_deg.to_radians() * 0.5).tan();
        let r = half_w / f_nat;
        let k_min = half / EDGE_MIN.acos();
        if r <= reach(k_min, half) {
            return Warp { f: half_w / reach(k_min, half), k: k_min, half };
        }
        if r >= reach(K_MAX, half) {
            return Warp { f: half_w / reach(K_MAX, half), k: K_MAX, half };
        }
        let (mut lo, mut hi) = (k_min, K_MAX);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if reach(mid, half) < r {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Warp { f: f_nat, k: 0.5 * (lo + hi), half }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slice {
    pub centre: f32,
    pub half: f32,
    pub w: u32,
    pub h: u32,
    pub vt: f32,
    pub th: f32,
}

pub fn slices(w: &Warp, n: usize, out_half_h: f32) -> Vec<Slice> {
    let n = n.max(1);
    let width = 2.0 * w.half / n as f32;
    (0..n)
        .map(|i| {
            let centre = -w.half + (i as f32 + 0.5) * width;
            let half = width * 0.5;
            let inner = if centre.abs() <= half { 0.0 } else { centre.abs() - half };
            let fpx = w.slope(inner).max(w.f * half.cos());
            let vt = (out_half_h / w.f + SHEAR_MAX.tan()) / half.cos() * 1.01;
            let tw = (2.0 * fpx * half.tan()).ceil().max(16.0) as u32;
            let th_px = (2.0 * fpx * vt).ceil().max(16.0) as u32;
            Slice { centre, half, w: tw, h: th_px, vt, th: vt * tw as f32 / th_px as f32 }
        })
        .collect()
}

pub fn uv_of(w: &Warp, s: &Slice, x: f32, y: f32, shear: f32) -> Vec2 {
    let d = w.theta_of(x) - s.centre;
    let hh = y / w.f + shear.clamp(-SHEAR_MAX, SHEAR_MAX).tan();
    Vec2::new(0.5 + 0.5 * d.tan() / s.th, 0.5 - 0.5 * (hh / d.cos()) / s.vt)
}

#[allow(clippy::type_complexity)]
pub fn slice_mesh(w: &Warp, s: &Slice, xa: f32, xb: f32, half_h: f32, shear: f32) -> Option<(Vec<[f32; 3]>, Vec<[f32; 2]>, Vec<u32>)> {
    let x0 = w.x_of(s.centre - s.half).max(xa);
    let x1 = w.x_of(s.centre + s.half).min(xb);
    if x1 - x0 < 0.5 {
        return None;
    }
    let cols = ((x1 - x0) / COL_PX).ceil().max(1.0) as usize;
    let (mut pos, mut uv, mut idx) = (vec![], vec![], vec![]);
    for c in 0..=cols {
        let x = x0 + (x1 - x0) * c as f32 / cols as f32;
        for r in 0..=ROWS {
            let y = -half_h + 2.0 * half_h * r as f32 / ROWS as f32;
            pos.push([2.0 * (x - xa) / (xb - xa) - 1.0, y / half_h, 0.0]);
            uv.push(uv_of(w, s, x, y, shear).to_array());
        }
    }
    let row = (ROWS + 1) as u32;
    for c in 0..cols as u32 {
        for r in 0..ROWS as u32 {
            let a = c * row + r;
            idx.extend_from_slice(&[a, a + row, a + row + 1, a, a + row + 1, a + 1]);
        }
    }
    Some((pos, uv, idx))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect2 {
    pub f: f32,
    pub yaw_l: f32,
    pub yaw_r: f32,
    pub gap: f32,
}

pub fn two_rect(wl: f32, wr: f32, gap: f32, f: f32) -> Rect2 {
    let (al, ar) = ((wl * 0.5 / f).atan(), (wr * 0.5 / f).atan());
    let g = gap * 0.5 * (al.cos().powi(2) + ar.cos().powi(2)) / f;
    let tot = 2.0 * al + 2.0 * ar + g;
    Rect2 { f, yaw_l: -(tot * 0.5 - al), yaw_r: tot * 0.5 - ar, gap: g }
}

pub fn pick_pair(list: &[(i32, i32, bool)], seat0: Option<usize>) -> Option<(usize, usize)> {
    if list.len() < 2 {
        return None;
    }
    let main = seat0.filter(|&i| i < list.len()).or_else(|| list.iter().position(|m| m.2)).unwrap_or(0);
    let (mx, my, _) = list[main];
    let other = (0..list.len()).filter(|&i| i != main).min_by_key(|&i| (list[i].0 - mx).abs() as i64 + 2 * (list[i].1 - my).abs() as i64)?;
    Some((main, other))
}

#[derive(Component)]
pub struct PanoCam {
    pub yaw: f32,
    pub level: bool,
}

pub fn cam_rotation(c: &PanoCam, yaw: f32, pitch: f32, shear: f32) -> Quat {
    if c.level {
        Quat::from_rotation_y(yaw) * Quat::from_rotation_y(-c.yaw) * Quat::from_rotation_x(pitch)
    } else {
        Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch - shear) * Quat::from_rotation_y(-c.yaw)
    }
}

pub fn head_angles(rot: Quat) -> (f32, f32) {
    let f = rot * Vec3::NEG_Z;
    ((-f.x).atan2(-f.z), f.y.clamp(-1.0, 1.0).asin())
}

struct WarpMesh {
    mesh: Handle<Mesh>,
    slice: Slice,
    xa: f32,
    xb: f32,
    half_h: f32,
}

#[derive(Clone, Debug, PartialEq)]
struct GeoKey {
    mode: Fov,
    main: UVec2,
    second: UVec2,
    second_right: bool,
    vfov_cdeg: i32,
}

#[derive(Resource, Default)]
pub struct PanoRig {
    pub mode: Option<Fov>,
    key: Option<GeoKey>,
    ents: Vec<Entity>,
    pub window: Option<Entity>,
    prev_mode: Option<WindowMode>,
    second_img: Option<Handle<Image>>,
    warp: Option<Warp>,
    meshes: Vec<WarpMesh>,
    shear: f32,
    ft: (u32, f64),
}

fn layers_for(second: bool) -> RenderLayers {
    RenderLayers::layer(if second { LAYER_SECOND } else { LAYER_MAIN })
}

#[allow(clippy::too_many_arguments)]
fn spawn_3d(commands: &mut Commands, target: RenderTarget, order: isize, cam: PanoCam, vfov: f32, near: f32, far: f32) -> Entity {
    commands
        .spawn((
            Camera3d::default(),
            Camera { order, ..default() },
            Projection::Perspective(PerspectiveProjection { fov: vfov, near, far, ..default() }),
            target,
            Transform::default(),
            cam,
        ))
        .id()
}

fn spawn_composite(commands: &mut Commands, target: RenderTarget, second: bool) -> Entity {
    commands
        .spawn((
            Camera2d,
            bevy::camera::Hdr,
            Camera { order: if second { 2 } else { 1 }, ..default() },
            Projection::Orthographic(OrthographicProjection { scaling_mode: ScalingMode::Fixed { width: 2.0, height: 2.0 }, ..OrthographicProjection::default_2d() }),
            target,
            layers_for(second),
        ))
        .id()
}

struct Build<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    images: &'a mut Assets<Image>,
    meshes: &'a mut Assets<Mesh>,
    mats: &'a mut Assets<ColorMaterial>,
}

#[allow(clippy::type_complexity)]
fn build(b: &mut Build, key: &GeoKey, main_t: RenderTarget, second_t: Option<RenderTarget>, near: f32, far: f32) -> (Vec<Entity>, Option<Warp>, Vec<WarpMesh>, String) {
    let mut ents = vec![];
    let mut wms = vec![];
    let (m, s2) = (key.main.as_vec2(), key.second.as_vec2());
    let (wl, wr) = if key.second_right { (m.x, s2.x) } else { (s2.x, m.x) };
    let gap = bezel_px();
    match key.mode {
        Fov::Normal => (ents, None, wms, String::new()),
        Fov::Two => {
            let r = two_rect(wl, wr, gap, (m.y * 0.5) / (key.vfov_cdeg as f32 / 200.0).to_radians().tan());
            let (ym, ys) = if key.second_right { (r.yaw_l, r.yaw_r) } else { (r.yaw_r, r.yaw_l) };
            ents.push(spawn_3d(b.commands, main_t, 1, PanoCam { yaw: ym, level: true }, 2.0 * (m.y * 0.5 / r.f).atan(), near, far));
            if let Some(t) = second_t {
                ents.push(spawn_3d(b.commands, t, 2, PanoCam { yaw: ys, level: true }, 2.0 * (s2.y * 0.5 / r.f).atan(), near, far));
            }
            let words = format!(
                "two monitors: {:.0} px focal, cameras at {:.1} and {:.1} deg, {:.1} deg across both, {:.1} deg each, {:.0} deg high, bezel {gap:.0} px = {:.2} deg",
                r.f, r.yaw_l.to_degrees(), r.yaw_r.to_degrees(),
                (2.0 * (wl * 0.5 / r.f).atan() + 2.0 * (wr * 0.5 / r.f).atan() + r.gap).to_degrees(), (2.0 * (wl * 0.5 / r.f).atan()).to_degrees(),
                (2.0 * (m.y * 0.5 / r.f).atan()).to_degrees(), r.gap.to_degrees()
            );
            (ents, None, wms, words)
        }
        Fov::Panorama | Fov::PanoTwo => {
            let two = key.mode == Fov::PanoTwo;
            let (half_w, out_h) = if two { ((wl + gap + wr) * 0.5, m.y.max(s2.y) * 0.5) } else { (m.x * 0.5, m.y * 0.5) };
            let w = Warp::fit(half_w, m.y, key.vfov_cdeg as f32 / 100.0, PANO_HALF);
            let sl = slices(&w, SLICES, out_h);
            let mut wins = vec![];
            if two {
                let left = (-half_w, -half_w + wl);
                let right = (half_w - wr, half_w);
                let (rm, rs) = if key.second_right { (left, right) } else { (right, left) };
                wins.push((main_t, rm, m.y * 0.5, false));
                if let Some(t) = second_t {
                    wins.push((t, rs, s2.y * 0.5, true));
                }
            } else {
                wins.push((main_t, (-half_w, half_w), m.y * 0.5, false));
            }
            let mut texels = 0u64;
            for (i, s) in sl.iter().enumerate() {
                let img = b.images.add(Image::new_target_texture(s.w, s.h, TextureFormat::Rgba8UnormSrgb, None));
                texels += s.w as u64 * s.h as u64;
                ents.push(spawn_3d(b.commands, RenderTarget::Image(img.clone().into()), -20 + i as isize, PanoCam { yaw: s.centre, level: false }, 2.0 * s.vt.atan(), near, far));
                let mat = b.mats.add(ColorMaterial { color: Color::WHITE, alpha_mode: AlphaMode2d::Opaque, texture: Some(img), ..default() });
                for (_, (xa, xb), hh, second) in &wins {
                    let Some((pos, uv, idx)) = slice_mesh(&w, s, *xa, *xb, *hh, 0.0) else { continue };
                    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
                        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
                        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
                        .with_inserted_indices(Indices::U32(idx));
                    let mh = b.meshes.add(mesh);
                    wms.push(WarpMesh { mesh: mh.clone(), slice: *s, xa: *xa, xb: *xb, half_h: *hh });
                    ents.push(
                        b.commands
                            .spawn((Mesh2d(mh), MeshMaterial2d(mat.clone()), Transform::default(), layers_for(*second), bevy::camera::visibility::NoFrustumCulling))
                            .id(),
                    );
                }
            }
            for (t, _, _, second) in wins {
                ents.push(spawn_composite(b.commands, t, second));
            }
            let words = format!(
                "panorama{}: {:.0} deg across {:.0} px, centre {:.0} px/rad ({:.0} deg high there), k {:.3}, edge compressed to {:.2}; {} slices {}, {:.2} Mpx",
                if two { " on two monitors" } else { "" },
                2.0 * PANO_HALF.to_degrees(), 2.0 * half_w, w.f, (2.0 * (m.y * 0.5 / w.f).atan()).to_degrees(), w.k,
                (w.half / w.k).cos(), sl.len(), sl.iter().map(|s| format!("{}x{}", s.w, s.h)).collect::<Vec<_>>().join(" "), texels as f64 / 1e6
            );
            (ents, Some(w), wms, words)
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn pano_frame(
    mut commands: Commands,
    mut rig: ResMut<PanoRig>,
    human: Option<Res<Human>>,
    shot: Option<Res<crate::shot::ShotRequest>>,
    second: (Res<SecondView>, Res<WantSecond>),
    mut main: Query<(&mut Camera, &RenderTarget, &Transform, &Projection), (With<MainCam>, Without<PanoCam>)>,
    mut cams: Query<(&PanoCam, &mut Transform), Without<MainCam>>,
    mut windows: Query<(Entity, &mut Window, Has<PrimaryWindow>)>,
    monitors: Query<(Entity, &Monitor, Has<PrimaryMonitor>)>,
    mut assets: (ResMut<Assets<Image>>, ResMut<Assets<Mesh>>, ResMut<Assets<ColorMaterial>>),
    real: Res<Time<Real>>,
) {
    let Ok((mut cam, target, head, proj)) = main.single_mut() else { return };
    let want = match (&human, crate::headset::on()) {
        (Some(h), true) => Fov::from_key(&h.s.headset_fov),
        _ => Fov::Normal,
    };
    let busy = second.0.window.is_some() || second.1 .0;
    BUSY.store(busy, Ordering::Relaxed);
    let offscreen = shot.is_some() || !matches!(target, RenderTarget::Window(_));
    let mut mode = effective(want, screens(), busy);
    let mut second_right = true;
    let mut pair = None;
    if mode.two_monitors() && !offscreen {
        let list: Vec<(Entity, &Monitor, bool)> = monitors.iter().collect();
        let xy: Vec<(i32, i32, bool)> = list.iter().map(|(_, m, p)| (m.physical_position.x, m.physical_position.y, *p)).collect();
        let seat0 = crate::second_view::seat_monitor_index(0, list.iter().map(|(e, m, _)| (*e, *m)).collect());
        pair = pick_pair(&xy, seat0).map(|(a, b)| (list[a].0, list[b].0, xy[b].0 >= xy[a].0));
        if pair.is_none() {
            mode = effective(want, 1, busy);
        }
    }
    if let Some((mon_main, mon_other, right)) = pair {
        second_right = right;
        if rig.window.is_none() {
            for (_, mut w, primary) in windows.iter_mut() {
                if primary {
                    rig.prev_mode = Some(w.mode);
                    w.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Entity(mon_main));
                }
            }
            let size = monitors.get(mon_other).map(|(_, m, _)| UVec2::new(m.physical_width, m.physical_height)).unwrap_or(UVec2::new(crate::VIEW_W, crate::VIEW_H));
            let w = commands
                .spawn(Window {
                    title: SECOND_TITLE.into(),
                    resolution: (size.x, size.y).into(),
                    mode: WindowMode::BorderlessFullscreen(MonitorSelection::Entity(mon_other)),
                    position: WindowPosition::Centered(MonitorSelection::Entity(mon_other)),
                    name: Some(iq_common::about::APP_ID.into()),
                    ..default()
                })
                .id();
            rig.window = Some(w);
        }
    } else if let Some(w) = rig.window.take() {
        commands.entity(w).despawn();
        if let Some(prev) = rig.prev_mode.take() {
            for (_, mut win, primary) in windows.iter_mut() {
                if primary {
                    win.mode = prev;
                }
            }
        }
    }
    let main_size = match target {
        RenderTarget::Image(t) => assets.0.get(&t.handle).map(|i| i.size()),
        _ => windows.iter().find(|w| w.2).map(|(_, w, _)| UVec2::new(w.width().round() as u32, w.height().round() as u32)),
    }
    .unwrap_or(UVec2::new(crate::VIEW_W, crate::VIEW_H))
    .max(UVec2::splat(16));
    let second_size = match rig.window.and_then(|e| windows.get(e).ok()) {
        Some((_, w, _)) => UVec2::new(w.width().round() as u32, w.height().round() as u32).max(UVec2::splat(16)),
        None => main_size,
    };
    let vfov = match proj {
        Projection::Perspective(p) => p.fov.to_degrees(),
        _ => crate::headset::FOV,
    };
    let vfov_cdeg = if mode == Fov::Normal { 0 } else { vfov.round() as i32 * 100 };
    let key = GeoKey { mode, main: main_size, second: if mode.two_monitors() { second_size } else { UVec2::ZERO }, second_right, vfov_cdeg };
    if rig.key.as_ref() != Some(&key) {
        for e in rig.ents.drain(..) {
            commands.entity(e).despawn();
        }
        let second_t = if mode.two_monitors() {
            match rig.window {
                Some(w) => Some(RenderTarget::Window(WindowRef::Entity(w))),
                None if offscreen => {
                    let h = assets.0.add(Image::new_target_texture(main_size.x, main_size.y, TextureFormat::Rgba8Unorm, Some(TextureFormat::Rgba8UnormSrgb)));
                    rig.second_img = Some(h.clone());
                    Some(RenderTarget::Image(h.into()))
                }
                None => None,
            }
        } else {
            None
        };
        let (near, far) = match proj {
            Projection::Perspective(p) => (p.near, p.far),
            _ => (0.05, 1400.0),
        };
        let (a0, a1, a2) = (&mut assets.0, &mut assets.1, &mut assets.2);
        let mut b = Build { commands: &mut commands, images: a0, meshes: a1, mats: a2 };
        let (ents, warp, wms, words) = build(&mut b, &key, target.clone(), second_t, near, far);
        rig.ents = ents;
        rig.warp = warp;
        rig.meshes = wms;
        rig.shear = 0.0;
        if std::env::var_os("VU_PANO_LOG").is_some() {
            eprintln!("vu_view: headset field of view {} (asked {}): {} x {} main{} {words}", mode.key(), want.key(), main_size.x, main_size.y,
                if mode.two_monitors() { format!(", {} x {} second on the {}", second_size.x, second_size.y, if second_right { "right" } else { "left" }) } else { String::new() });
        }
        rig.key = Some(key);
        rig.mode = Some(mode);
    }
    if std::env::var_os("VU_PANO_LOG").is_some() && shot.as_ref().is_some_and(|r| r.frames() == 60) {
        if let Projection::Perspective(p) = proj {
            eprintln!("vu_view: main camera fov {:.2} deg, aspect {:.3}, clip y scale {:.4} (1/tan(fov/2) {:.4})", p.fov.to_degrees(), p.aspect_ratio, cam.clip_from_view().y_axis.y, 1.0 / (p.fov * 0.5).tan());
        }
    }
    let draw_main = mode == Fov::Normal;
    if cam.is_active != draw_main {
        cam.is_active = draw_main;
    }
    let (yaw, pitch) = head_angles(head.rotation);
    let shear = pitch.clamp(-SHEAR_MAX, SHEAR_MAX);
    if let Some(w) = rig.warp {
        if (shear - rig.shear).abs() > 1e-4 {
            rig.shear = shear;
            for wm in &rig.meshes {
                if let (Some(mut mesh), Some((_, uv, _))) = (assets.1.get_mut(&wm.mesh), slice_mesh(&w, &wm.slice, wm.xa, wm.xb, wm.half_h, shear)) {
                    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
                }
            }
        }
    }
    let shear = rig.shear;
    for (pc, mut tf) in cams.iter_mut() {
        *tf = Transform { translation: head.translation, rotation: cam_rotation(pc, yaw, pitch, shear), scale: Vec3::ONE };
    }
    if let Some(req) = shot {
        let f = req.frames();
        if f == 90 {
            if let (Some(h), Ok(path)) = (rig.second_img.clone(), std::env::var("VU_SHOT_PANO2")) {
                let _ = std::fs::remove_file(&path);
                commands.spawn(Screenshot::image(h)).observe(save_to_disk(path));
            }
        }
        if (30..90).contains(&f) {
            rig.ft.0 += 1;
            rig.ft.1 += real.delta_secs_f64();
        }
        if f == 90 && rig.ft.0 > 0 && std::env::var_os("VU_PANO_LOG").is_some() {
            eprintln!("vu_view: headset field of view {}: frame time {:.2} ms (mean of {} offscreen frames)", mode.key(), rig.ft.1 * 1000.0 / rig.ft.0 as f64, rig.ft.0);
        }
    }
}

pub struct PanoPlugin;

impl Plugin for PanoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PanoRig>().add_systems(Update, pano_frame.after(crate::headset::drive_headset));
        if std::env::var_os("VU_SHOT").is_some() && std::env::var_os("VU_PANO_LOG").is_some() {
            let fast = bevy::winit::UpdateMode::reactive_low_power(std::time::Duration::from_millis(1));
            app.insert_resource(bevy::winit::WinitSettings { focused_mode: fast, unfocused_mode: fast });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deg(r: f32) -> f32 {
        r.to_degrees()
    }

    #[test]
    fn the_warp_puts_180_degrees_on_one_monitor_with_a_natural_centre_and_compressed_sides() {
        let w = Warp::fit(800.0, 900.0, 65.0, PANO_HALF);
        let f_nat = 450.0 / (32.5f32).to_radians().tan();
        assert!((w.f - f_nat).abs() < 0.5, "16:9: the centre at the headset view's own detail ({} v {f_nat})", w.f);
        assert!((w.x_of(PANO_HALF) - 800.0).abs() < 0.5 && (w.x_of(-PANO_HALF) + 800.0).abs() < 0.5, "90 degrees each way reach the edges");
        assert_eq!(w.x_of(0.0), 0.0);
        let mut last = -1e9;
        for i in -90..=90 {
            let a = (i as f32).to_radians();
            let x = w.x_of(a);
            assert!(x > last, "monotone at {i} deg");
            last = x;
            assert!((w.x_of(-a) + x).abs() < 1e-3, "left as right");
            assert!((w.theta_of(x) - a).abs() < 1e-4, "the inverse at {i} deg");
        }
        assert!((w.slope(0.0) - w.f).abs() < 1e-3);
        let edge = w.slope(PANO_HALF) / w.slope(0.0);
        assert!((EDGE_MIN..0.4).contains(&edge), "the sides compressed toward the edge: {edge}");
        assert!(w.slope(30f32.to_radians()) / w.f > 0.85, "the middle third near natural detail");
        let at = |d: f32| w.x_of(d.to_radians());
        assert!((at(10.0) - w.f * 10f32.to_radians()).abs() < 2.0, "10 degrees: nearly a perspective camera's");
        assert!(at(45.0) > 500.0 && at(45.0) < 560.0, "45 degrees at {}", at(45.0));
        assert!(at(70.0) > 700.0 && at(70.0) < 760.0, "70 degrees at {}", at(70.0));
    }

    #[test]
    fn a_narrow_screen_compresses_at_most_edge_min_and_a_wide_one_sharpens_the_centre() {
        let narrow = Warp::fit(400.0, 900.0, 65.0, PANO_HALF);
        assert!((narrow.slope(PANO_HALF) / narrow.f - EDGE_MIN).abs() < 1e-3);
        assert!((narrow.x_of(PANO_HALF) - 400.0).abs() < 0.5);
        let wide = Warp::fit(1630.0, 900.0, 65.0, PANO_HALF);
        assert_eq!(wide.k, K_MAX);
        assert!((wide.x_of(PANO_HALF) - 1630.0).abs() < 0.5);
        assert!(deg(2.0 * (450.0 / wide.f).atan()) < 50.0, "two monitors: a sharper centre");
        assert!(wide.slope(PANO_HALF) / wide.f > 0.8, "and little compression");
    }

    #[test]
    fn the_slices_meet_seamlessly_and_cover_the_screen() {
        let w = Warp::fit(800.0, 900.0, 65.0, PANO_HALF);
        let sl = slices(&w, SLICES, 450.0);
        assert_eq!(sl.len(), SLICES);
        assert!((sl[0].centre - sl[0].half + PANO_HALF).abs() < 1e-5 && (sl[SLICES - 1].centre + sl[SLICES - 1].half - PANO_HALF).abs() < 1e-5);
        let c = uv_of(&w, &sl[SLICES / 2], 0.0, 0.0, 0.0);
        assert!((c - Vec2::splat(0.5)).length() < 1e-4, "the centre slice's middle is the screen's centre");
        for i in 0..SLICES - 1 {
            let (a, b) = (&sl[i], &sl[i + 1]);
            assert!((a.centre + a.half - (b.centre - b.half)).abs() < 1e-5, "contiguous");
            let x = w.x_of(a.centre + a.half);
            for (y, sh) in [(-450.0, 0.0), (-200.0, 0.1), (0.0, 0.0), (300.0, -0.2), (450.0, SHEAR_MAX), (-450.0, -SHEAR_MAX)] {
                let (ua, ub) = (uv_of(&w, a, x, y, sh), uv_of(&w, b, x, y, sh));
                assert!(ua.x <= 1.0 && ua.x > 0.995 && ub.x >= 0.0 && ub.x < 0.005, "the seam at the slices' edges: {ua} {ub}");
                assert!((ua.y - ub.y).abs() < 1e-4, "the same height either side of the seam");
                assert!((0.0..=1.0).contains(&ua.y), "the texture covers the screen's height");
            }
        }
        let mut xs = vec![];
        for s in &sl {
            let (pos, uv, idx) = slice_mesh(&w, s, -800.0, 800.0, 450.0, 0.0).unwrap();
            assert_eq!(pos.len(), uv.len());
            assert!(idx.iter().all(|&i| (i as usize) < pos.len()));
            assert!(uv.iter().all(|t| (-1e-3..=1.001).contains(&t[0]) && (0.0..=1.0).contains(&t[1])));
            let lo = pos.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
            let hi = pos.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
            xs.push((lo, hi));
        }
        assert!((xs[0].0 + 1.0).abs() < 1e-4 && (xs[SLICES - 1].1 - 1.0).abs() < 1e-4, "edge to edge");
        for i in 0..SLICES - 1 {
            assert!((xs[i].1 - xs[i + 1].0).abs() < 1e-5, "no gap or overlap between slices");
        }
        assert!(sl[SLICES / 2].w as f32 >= 2.0 * w.f * (sl[2].half).tan() - 1.0);
    }

    #[test]
    fn the_panorama_on_two_monitors_splits_at_the_bezel() {
        let gap = 60.0;
        let half_w = (1600.0 + gap + 1600.0) * 0.5;
        let w = Warp::fit(half_w, 900.0, 65.0, PANO_HALF);
        let sl = slices(&w, SLICES, 450.0);
        let left: Vec<_> = sl.iter().filter_map(|s| slice_mesh(&w, s, -half_w, -half_w + 1600.0, 450.0, 0.1)).collect();
        let right: Vec<_> = sl.iter().filter_map(|s| slice_mesh(&w, s, half_w - 1600.0, half_w, 450.0, 0.1)).collect();
        assert_eq!(left.len(), 3, "the centre slice shows on both sides of the bezel");
        assert_eq!(right.len(), 3);
        let edge = w.theta_of(-gap * 0.5);
        assert!((deg(edge) + deg(gap * 0.5 / w.f)).abs() < 0.05);
    }

    #[test]
    fn two_monitors_turn_their_cameras_so_the_horizon_runs_on_across_the_bezel() {
        let f = 450.0 / 32.5f32.to_radians().tan();
        let r = two_rect(1600.0, 1600.0, 60.0, f);
        assert!((r.yaw_l + r.yaw_r).abs() < 1e-4, "equal monitors: symmetric");
        let a = (800.0 / r.f).atan();
        assert!((2.0 * a - 2.0 * (32.5f32.to_radians().tan() * 16.0 / 9.0).atan()).abs() < 1e-4, "each monitor as wide as Normal: {}", deg(2.0 * a));
        let span = (r.yaw_r + a) - (r.yaw_l - a);
        assert!((190.0..200.0).contains(&deg(span)), "twice Normal's width with the bezel: {}", deg(span));
        let hidden = (r.yaw_r - a) - (r.yaw_l + a);
        assert!((hidden - r.gap).abs() < 1e-4 && deg(hidden) > 0.5 && deg(hidden) < 3.0, "the bezel hides its own angle: {}", deg(hidden));
        let r0 = two_rect(1600.0, 1600.0, 0.0, f);
        assert!(((r0.yaw_r - (800.0 / r0.f).atan()) - (r0.yaw_l + (800.0 / r0.f).atan())).abs() < 1e-4);
        let u = two_rect(1920.0, 1280.0, 60.0, f);
        let (al, ar) = ((960.0 / u.f).atan(), (640.0 / u.f).atan());
        assert!(((u.yaw_l - al) + (u.yaw_r + ar)).abs() < 1e-4);
    }

    #[test]
    fn the_choice_falls_back_without_a_free_second_monitor() {
        for f in Fov::ALL {
            assert_eq!(Fov::from_key(f.key()), f);
            assert_eq!(effective(f, 2, false), f, "two monitors: as asked");
        }
        assert_eq!(Fov::from_key("fisheye"), Fov::Normal);
        assert_eq!(Fov::Normal.next(), Fov::Panorama);
        assert_eq!(Fov::PanoTwo.next(), Fov::Normal);
        assert_eq!(effective(Fov::Two, 1, false), Fov::Normal, "one monitor: two monitors' view falls back to normal");
        assert_eq!(effective(Fov::PanoTwo, 1, false), Fov::Panorama, "one monitor: the panorama on it");
        assert_eq!(effective(Fov::Two, 2, true), Fov::Normal, "the second monitor busy with the other player");
        assert_eq!(effective(Fov::Panorama, 1, false), Fov::Panorama);
        assert!(fov_text("two", 1, false).contains("only one monitor is connected: normal for now"));
        assert!(fov_text("pano_two", 1, false).contains("panorama on this one for now"));
        assert!(fov_text("two", 2, true).contains("the second monitor shows the other player"));
        assert!(!fov_text("two", 2, false).contains("for now"));
        assert!(fov_text("normal", 1, false).starts_with("NORMAL"));
    }

    #[test]
    fn the_cameras_turn_with_the_head_and_the_horizon_stays_level() {
        let (yaw, pitch) = (0.7f32, -0.1f32);
        let head = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
        let (y2, p2) = head_angles(head);
        assert!((y2 - yaw).abs() < 1e-5 && (p2 - pitch).abs() < 1e-5);
        let slice = PanoCam { yaw: 0.4, level: false };
        let r = cam_rotation(&slice, yaw, pitch, pitch);
        assert!((r * Vec3::NEG_Z).y.abs() < 1e-5 && (r * Vec3::X).y.abs() < 1e-5);
        let w = Warp::fit(800.0, 900.0, 65.0, PANO_HALF);
        let mid = slices(&w, SLICES, 450.0)[SLICES / 2];
        let uv = uv_of(&w, &mid, 0.0, 0.0, pitch);
        let rc = cam_rotation(&PanoCam { yaw: 0.0, level: false }, yaw, pitch, pitch);
        let d = rc * Vec3::new((uv.x - 0.5) * 2.0 * mid.th, (0.5 - uv.y) * 2.0 * mid.vt, -1.0);
        assert!((d.normalize() - head * Vec3::NEG_Z).length() < 1e-4, "the throw's centre is the panorama's centre");
        let steep = cam_rotation(&slice, yaw, -0.9, -SHEAR_MAX);
        assert!((steep * Vec3::NEG_Z).y < -0.5);
        let mon = cam_rotation(&PanoCam { yaw: -0.5, level: true }, yaw, pitch, 0.0);
        assert!((mon * Vec3::X).y.abs() < 1e-5 && ((mon * Vec3::NEG_Z).y - pitch.sin()).abs() < 1e-5);
    }

    #[test]
    fn the_second_monitor_is_the_one_beside_the_main_one() {
        assert_eq!(pick_pair(&[(0, 0, true)], None), None, "one monitor: none");
        assert_eq!(pick_pair(&[(0, 0, false), (1920, 0, true)], None), Some((1, 0)), "the primary is the main one");
        assert_eq!(pick_pair(&[(0, 0, true), (1920, 0, false), (-1920, 0, false), (0, 1080, false)], None), Some((0, 1)));
        assert_eq!(pick_pair(&[(0, 0, true), (1920, 0, false), (3840, 0, false)], Some(2)), Some((2, 1)), "the lobby's seat 0 first");
    }
}
