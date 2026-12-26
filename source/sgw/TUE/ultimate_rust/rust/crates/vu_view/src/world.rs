// SPDX-License-Identifier: MPL-2.0

use crate::geom::*;
use crate::{MainCam, VIEW_H};
use bevy::camera::visibility::Visibility;
use bevy::camera::Hdr;
use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::ShaderType;
use bevy::render::RenderApp;
use bevy::shader::ShaderRef;
use bevy::light::{CascadeShadowConfigBuilder, GlobalAmbientLight, NotShadowCaster};
use bevy::prelude::*;
use vu_sim::field::{BRICK, ENDZONE, GOAL_LINE, HALF_L, HALF_W, LENGTH, WIDTH};

pub const FIELD_GREEN: Color = Color::srgb(0.2, 0.47, 0.22);
pub const GRASS: Color = Color::srgb(0.16, 0.38, 0.18);
pub const LINE: Color = Color::srgb(0.95, 0.95, 0.92);

pub struct Light {
    pub sun: (f32, f32),
    pub colour: Color,
    pub energy: f32,
    pub top: Color,
    pub horizon: Color,
    pub ambient: f32,
}

pub fn light_named(n: &str) -> Light {
    match n {
        "late" => Light { sun: (14.0, -150.0), colour: Color::srgb(1.0, 0.8, 0.58), energy: 1.45, top: Color::srgb(0.3, 0.45, 0.72), horizon: Color::srgb(0.95, 0.78, 0.6), ambient: 0.7 },
        "coast" => Light { sun: (34.0, -40.0), colour: Color::srgb(0.93, 0.95, 1.0), energy: 0.8, top: Color::srgb(0.48, 0.58, 0.7), horizon: Color::srgb(0.8, 0.84, 0.87), ambient: 1.2 },
        _ => Light { sun: (55.0, -30.0), colour: Color::WHITE, energy: 1.1, top: Color::srgb(0.32, 0.52, 0.82), horizon: Color::srgb(0.72, 0.8, 0.88), ambient: 1.0 },
    }
}

#[derive(Resource, Clone)]
pub struct SceneCfg {
    pub pickup: bool,
    pub light: String,
}

impl SceneCfg {
    pub fn from_env() -> SceneCfg {
        let pickup = std::env::var("VU_SCENE").map(|v| v == "pickup").unwrap_or(false) || crate::args::config().args.pickup;
        let light = std::env::var("VU_LIGHT").unwrap_or_else(|_| if pickup { "coast".into() } else { "day".into() });
        SceneCfg { pickup, light }
    }
}

#[derive(Component)]
pub struct Paint;
#[derive(Component)]
pub struct SkyDome;
#[derive(Component)]
pub struct WindSock(pub usize);

pub const LUX: f32 = 3_132.0;
pub const AMBIENT: f32 = 997.0;
pub const AMBIENT_TINT: [f32; 3] = [1.1, 1.4, 1.7];

static FILMIC_SHADER: std::sync::OnceLock<Handle<Shader>> = std::sync::OnceLock::new();

#[derive(Component, ExtractComponent, Clone, Copy, ShaderType)]
#[extract_app(RenderApp)]
pub struct GodotFilmic {
    pub white: f32,
    pub exposure: f32,
    pub pad0: f32,
    pub pad1: f32,
}

impl Default for GodotFilmic {
    fn default() -> Self {
        GodotFilmic { white: 1.0, exposure: 1.0, pad0: 0.0, pad1: 0.0 }
    }
}

impl FullscreenMaterial for GodotFilmic {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(FILMIC_SHADER.get().expect("GodotFilmic shader").clone())
    }
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        let sh = app.world_mut().resource_mut::<Assets<Shader>>().add(Shader::from_wgsl(include_str!("godot_filmic.wgsl"), "godot_filmic.wgsl"));
        let _ = FILMIC_SHADER.set(sh);
        app.add_plugins(FullscreenMaterialPlugin::<GodotFilmic>::default());
        app.insert_resource(SceneCfg::from_env())
            .add_systems(Startup, (build_world, build_field, build_windsocks, build_mountains))
            .add_systems(Update, (camera_look, camera_extras, sky_follows, update_socks));
    }
}

fn camera_look(mut commands: Commands, cams: Query<Entity, Added<Camera3d>>) {
    for e in cams.iter() {
        commands.entity(e).insert((Hdr, Tonemapping::None, bevy::core_pipeline::tonemapping::DebandDither::Disabled, GodotFilmic::default()));
    }
}

fn camera_extras(mut cams: Query<&mut Projection, Added<MainCam>>) {
    for mut p in cams.iter_mut() {
        if let Projection::Perspective(pp) = &mut *p {
            pp.far = 1400.0;
            pp.near = 0.05;
        }
    }
}

fn sky_follows(cam: Query<&Transform, (With<MainCam>, Without<SkyDome>)>, mut dome: Query<&mut Transform, With<SkyDome>>) {
    if let (Ok(c), Ok(mut d)) = (cam.single(), dome.single_mut()) {
        d.translation = c.translation;
    }
}

pub fn sky_mesh(top: Color, horizon: Color) -> Mesh {
    let ground_h = Color::srgb(0.3, 0.45, 0.3);
    let ground_b = Color::srgb(0.14, 0.3, 0.15);
    let lin = |c: Color| c.to_linear();
    let mix = |a: LinearRgba, b: LinearRgba, t: f32| LinearRgba::new(a.red + (b.red - a.red) * t, a.green + (b.green - a.green) * t, a.blue + (b.blue - a.blue) * t, 1.0);
    let (segs, rings) = (48u32, 96u32);
    let mut b = Builder::default();
    let rad = 30000.0f32;
    let mut ring_pts: Vec<Vec<(Vec3, LinearRgba)>> = vec![];
    for r in 0..=rings {
        let u = r as f32 / rings as f32;
        let ang = if u < 0.5 { let s = u * 2.0; s.powf(1.0) * std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 + (u - 0.5) * 2.0 * std::f32::consts::FRAC_PI_2 };
        let ang = {
            let h = std::f32::consts::FRAC_PI_2;
            let d = ang - h;
            h + d.signum() * d.abs().powf(1.6) / h.powf(0.6)
        };
        let y = ang.cos();
        let col = if y >= 0.0 {
            let c = 1.0 - ang / std::f32::consts::FRAC_PI_2;
            mix(lin(horizon), lin(top), (1.0 - (1.0 - c).powf(1.0 / 0.15)).clamp(0.0, 1.0))
        } else {
            let c = (ang - std::f32::consts::FRAC_PI_2) / std::f32::consts::FRAC_PI_2;
            mix(lin(ground_h), lin(ground_b), (1.0 - (1.0 - c).powf(1.0 / 0.02)).clamp(0.0, 1.0))
        };
        let mut row = vec![];
        for i in 0..=segs {
            let ph = std::f32::consts::TAU * i as f32 / segs as f32;
            row.push((Vec3::new(ang.sin() * ph.cos(), ang.cos(), ang.sin() * ph.sin()) * rad, col));
        }
        ring_pts.push(row);
    }
    for r in 0..rings as usize {
        for i in 0..segs as usize {
            let (a, bq, c, d) = (ring_pts[r][i], ring_pts[r][i + 1], ring_pts[r + 1][i], ring_pts[r + 1][i + 1]);
            let col = |l: LinearRgba| Color::LinearRgba(l);
            b.tri([a.0, c.0, bq.0], [col(a.1), col(c.1), col(bq.1)], Some(Vec3::Y));
            b.tri([bq.0, c.0, d.0], [col(bq.1), col(c.1), col(d.1)], Some(Vec3::Y));
        }
    }
    b.build()
}

fn build_world(
    mut commands: Commands,
    cfg: Res<SceneCfg>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let l = light_named(&cfg.light);
    commands.spawn((
        Mesh3d(meshes.add(sky_mesh(l.top, l.horizon))),
        MeshMaterial3d(mats.add(StandardMaterial { base_color: Color::WHITE, unlit: true, cull_mode: None, fog_enabled: false, ..default() })),
        Transform::default(),
        NotShadowCaster,
        SkyDome,
    ));
    let q = Quat::from_euler(EulerRot::YXZ, l.sun.1.to_radians(), (-l.sun.0).to_radians(), 0.0);
    commands.spawn((
        DirectionalLight { illuminance: l.energy * LUX, color: l.colour, shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { maximum_distance: 220.0, first_cascade_far_bound: 20.0, ..default() }.build(),
        Transform::from_rotation(q),
    ));
    let (amb, bright) = ambient_for(&l);
    commands.insert_resource(GlobalAmbientLight { color: amb, brightness: bright, ..default() });
    commands.insert_resource(ClearColor(l.horizon));
    let _ = VIEW_H;
}

fn spawn_box(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    size: Vec3,
    pos: Vec3,
    c: Color,
    unshaded: bool,
) -> Entity {
    let m = if unshaded { unlit(c) } else { mat(c, 1.0) };
    commands
        .spawn((Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))), MeshMaterial3d(mats.add(m)), Transform::from_translation(pos)))
        .id()
}

fn build_field(mut commands: Commands, cfg: Res<SceneCfg>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let (hl, hw, gl, bk) = (HALF_L as f32, HALF_W as f32, GOAL_LINE as f32, BRICK as f32);
    let _ = (hl, hw);
    let vis = if cfg.pickup { Visibility::Hidden } else { Visibility::Inherited };
    spawn_box(&mut commands, &mut meshes, &mut mats, Vec3::new(900.0, 0.1, 900.0), Vec3::new(0.0, -0.06, 0.0), GRASS, false);
    let mut paint = |commands: &mut Commands, size: Vec3, pos: Vec3, c: Color, unshaded: bool| {
        let e = spawn_box(commands, &mut meshes, &mut mats, size, pos, c, unshaded);
        commands.entity(e).insert((Paint, vis));
    };
    paint(&mut commands, Vec3::new(LENGTH as f32, 0.02, WIDTH as f32), Vec3::ZERO, FIELD_GREEN, false);
    for s in [-1.0f32, 1.0] {
        paint(&mut commands, Vec3::new(ENDZONE as f32, 0.025, WIDTH as f32), Vec3::new(s * (gl + ENDZONE as f32 / 2.0), 0.0, 0.0), Color::srgb(0.24, 0.52, 0.27), false);
    }
    let w = 0.12f32;
    for z in [-hw, hw] {
        paint(&mut commands, Vec3::new(LENGTH as f32 + w, 0.04, w), Vec3::new(0.0, 0.01, z), LINE, true);
    }
    for x in [-hl, -gl, gl, hl] {
        paint(&mut commands, Vec3::new(w, 0.04, WIDTH as f32 + w), Vec3::new(x, 0.01, 0.0), LINE, true);
    }
    for s in [-1.0f32, 1.0] {
        let bx = s * (gl - bk);
        paint(&mut commands, Vec3::new(1.0, 0.04, w), Vec3::new(bx, 0.01, 0.0), LINE, true);
        paint(&mut commands, Vec3::new(w, 0.04, 1.0), Vec3::new(bx, 0.01, 0.0), LINE, true);
    }
    let cone = meshes.add(crate::geom::Shape::cylinder(0.03, 0.15, 0.35, 16, true).into_mesh());
    let orange = mats.add(mat(Color::srgb(1.0, 0.5, 0.1), 1.0));
    for x in [-hl, -gl, gl, hl] {
        for z in [-hw, hw] {
            commands.spawn((Mesh3d(cone.clone()), MeshMaterial3d(orange.clone()), Transform::from_xyz(x, 0.17, z)));
        }
    }
}

fn build_windsocks(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    const SOCK_OFF: f32 = 4.0;
    const SOCK_POLE: f32 = 4.0;
    const SOCK_LEN: f32 = 1.4;
    let pole_m = mats.add(mat(Color::srgb(0.85, 0.85, 0.85), 1.0));
    let orange = mats.add(mat(Color::srgb(1.0, 0.42, 0.08), 1.0));
    let white = mats.add(mat(Color::srgb(0.97, 0.97, 0.97), 1.0));
    let pole = meshes.add(Shape::cylinder(0.035, 0.05, SOCK_POLE + 0.3, 12, true).into_mesh());
    let bands: Vec<Handle<Mesh>> = (0..5)
        .map(|k| {
            let r0 = 0.24 + (0.1 - 0.24) * (k as f32 / 5.0);
            let r1 = 0.24 + (0.1 - 0.24) * ((k + 1) as f32 / 5.0);
            meshes.add(Shape::cylinder(r1, r0, SOCK_LEN / 5.0, 16, false).into_mesh())
        })
        .collect();
    let mut i = 0;
    for x in [-(GOAL_LINE as f32), 0.0, GOAL_LINE as f32] {
        for zs in [-1.0f32, 1.0] {
            let base = Vec3::new(x, 0.0, zs * (HALF_W as f32 + SOCK_OFF));
            commands.spawn((Mesh3d(pole.clone()), MeshMaterial3d(pole_m.clone()), Transform::from_translation(base + Vec3::Y * (SOCK_POLE + 0.3) * 0.5)));
            commands
                .spawn((Transform::from_translation(base + Vec3::Y * SOCK_POLE), Visibility::default(), WindSock(i)))
                .with_children(|p| {
                    for k in 0..5 {
                        p.spawn((
                            Mesh3d(bands[k].clone()),
                            MeshMaterial3d(if k % 2 == 0 { orange.clone() } else { white.clone() }),
                            Transform::from_xyz(SOCK_LEN / 5.0 * (k as f32 + 0.5), 0.0, 0.0).with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2)),
                        ));
                    }
                });
            i += 1;
        }
    }
}

fn update_socks(sim: NonSend<crate::sim::Sim>, mut socks: Query<(&WindSock, &mut Transform)>) {
    let w = Vec3::new(sim.m.wind.x, 0.0, sim.m.wind.z);
    let sp = w.length();
    let yaw = if sp > 0.05 { (-w.z).atan2(w.x) } else { 0.0 };
    let full = 8.0f32;
    let k = (sp / full).clamp(0.0, 1.0);
    let droop = 82f32.to_radians() + (4f32.to_radians() - 82f32.to_radians()) * k;
    for (s, mut t) in socks.iter_mut() {
        let flutter = 0.06 * (sim.m.clock as f32 * 5.3 + s.0 as f32 * 1.7).sin() * (sp / 3.0).clamp(0.0, 1.0);
        t.rotation = Quat::from_axis_angle(Vec3::Y, yaw + flutter) * Quat::from_axis_angle(Vec3::Z, -droop + 0.5 * flutter);
    }
}

impl Shape {
    pub fn into_mesh(self) -> Mesh {
        let mut b = Builder::default();
        b.add(&self, Mat3::IDENTITY, Vec3::ZERO, Color::WHITE);
        b.build()
    }
}

fn os2s(seed: i32, x: f64, y: f64) -> f64 {
    const PX: i32 = 501125321;
    const PY: i32 = 1136930381;
    let sqrt3 = 3f64.sqrt();
    let (f2, g2) = (0.5 * (sqrt3 - 1.0), (3.0 - sqrt3) / 6.0);
    let t = (x + y) * f2;
    let (sx, sy) = (x + t, y + t);
    let (i, j) = (sx.floor() as i32, sy.floor() as i32);
    let mut value = 0.0;
    for dj in -1..=2 {
        for di in -1..=2 {
            let (vi, vj) = (i + di, j + dj);
            let u = (vi + vj) as f64 * g2;
            let (ox, oy) = (x - (vi as f64 - u), y - (vj as f64 - u));
            let a = 2.0 / 3.0 - ox * ox - oy * oy;
            if a <= 0.0 {
                continue;
            }
            let mut h = seed ^ vi.wrapping_mul(PX) ^ vj.wrapping_mul(PY);
            h = h.wrapping_mul(0x27d4eb2d);
            h ^= h >> 15;
            let k = (((h >> 1) & 127) as usize) % 24;
            let ang = (82.5f64 - 15.0 * k as f64).to_radians();
            value += a * a * a * a * (ox * ang.cos() + oy * ang.sin());
        }
    }
    value * 18.24196194486065
}

fn fnl_ridged_1d(seed: i32, frequency: f64, x: f64) -> f64 {
    let (mut sum, mut amp, mut xx, mut yy) = (0.0, 1.0 / (1.0 + 0.5 + 0.25 + 0.125 + 0.0625), x * frequency, 0.0);
    for o in 0..5 {
        let n = os2s(seed + o, xx, yy).abs();
        sum += (n * -2.0 + 1.0) * amp;
        xx *= 2.0;
        yy *= 2.0;
        amp *= 0.5;
    }
    sum
}

fn build_mountains(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    struct L {
        z: f32,
        low: f32,
        high: f32,
        foot: Color,
        top: Color,
        snow_line: f32,
        seed: u32,
        freq: f32,
    }
    let layers = [
        L { z: -720.0, low: 14.0, high: 70.0, foot: Color::srgb(0.13, 0.21, 0.22), top: Color::srgb(0.2, 0.29, 0.31), snow_line: 999.0, seed: 3, freq: 0.0026 },
        L { z: -980.0, low: 25.0, high: 130.0, foot: Color::srgb(0.26, 0.34, 0.41), top: Color::srgb(0.36, 0.44, 0.52), snow_line: 112.0, seed: 7, freq: 0.0021 },
        L { z: -1260.0, low: 40.0, high: 170.0, foot: Color::srgb(0.44, 0.51, 0.6), top: Color::srgb(0.56, 0.62, 0.7), snow_line: 138.0, seed: 11, freq: 0.0017 },
    ];
    let snow = Color::srgb(0.88, 0.9, 0.94);
    let m = mats.add(StandardMaterial { base_color: Color::WHITE, unlit: true, cull_mode: None, fog_enabled: false, ..default() });
    for l in &layers {
        let n = 500;
        let top: Vec<Vec3> = (0..=n)
            .map(|i| {
                let x = -2200.0 + 4400.0 * i as f32 / n as f32;
                let v = (fnl_ridged_1d(l.seed as i32, l.freq as f64, x as f64) as f32 * 0.5 + 0.5).clamp(0.0, 1.0);
                Vec3::new(x, l.low + (l.high - l.low) * v.powf(1.6), l.z + 30.0 * (x * 0.004).sin())
            })
            .collect();
        let mut b = Builder::default();
        for i in 0..n {
            let (a, bb) = (top[i], top[i + 1]);
            let a0 = Vec3::new(a.x, -5.0, a.z);
            let b0 = Vec3::new(bb.x, -5.0, bb.z);
            let am = Vec3::new(a.x, a.y.min(l.snow_line), a.z);
            let bm = Vec3::new(bb.x, bb.y.min(l.snow_line), bb.z);
            let rock_a = lerp_color(l.foot, l.top, (am.y / l.high).clamp(0.0, 1.0));
            let rock_b = lerp_color(l.foot, l.top, (bm.y / l.high).clamp(0.0, 1.0));
            let ca = if a.y > l.snow_line { snow } else { rock_a };
            let cb = if bb.y > l.snow_line { snow } else { rock_b };
            for (p, c) in [
                ([a0, am, bm], [l.foot, rock_a, rock_b]),
                ([a0, bm, b0], [l.foot, rock_b, l.foot]),
                ([am, a, bb], [rock_a, ca, cb]),
                ([am, bb, bm], [rock_a, cb, rock_b]),
            ] {
                b.tri(p, c, Some(Vec3::Y));
            }
        }
        commands.spawn((Mesh3d(meshes.add(b.build())), MeshMaterial3d(m.clone()), Transform::default(), NotShadowCaster));
    }
}

pub fn ambient_for(l: &Light) -> (Color, f32) {
    let amb = lerp_color(l.top, l.horizon, 0.5);
    let a = amb.to_linear();
    let (r, g, bl) = (a.red * AMBIENT_TINT[0], a.green * AMBIENT_TINT[1], a.blue * AMBIENT_TINT[2]);
    let mx = r.max(g).max(bl);
    (Color::linear_rgb(r / mx, g / mx, bl / mx), l.ambient * AMBIENT * mx)
}
