// SPDX-License-Identifier: MPL-2.0

use crate::athlete::*;
use crate::bodies::*;
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

#[derive(Resource, Clone)]
pub struct GalleryRequest {
    pub dir: String,
}

impl GalleryRequest {
    pub fn from_env() -> Option<GalleryRequest> {
        Some(GalleryRequest { dir: std::env::var("VU_GALLERY").ok()? })
    }
}

pub struct GalleryPlugin;

impl Plugin for GalleryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(Update, (drive, apply_poses).chain());
    }
}

const W: u32 = 800;
const H: u32 = 800;

#[derive(Resource)]
struct Target(Handle<Image>);

#[derive(Component)]
struct Cam;

enum Stage {
    Clip { name: String, time: f32, tag: &'static str },
    Speeds,
    Kits,
    Backs,
}

#[derive(Resource, Default)]
struct Gallery {
    variant: String,
    stages: Vec<Stage>,
    next: usize,
    wait: u32,
    spawned: bool,
    stage_roots: Vec<Entity>,
    started: Option<std::time::Instant>,
    ready_at: Option<std::time::Instant>,
    done_wait: u32,
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, db: Res<Db>, req: Res<GalleryRequest>, assets: Res<AssetServer>, mut lib: ResMut<Library>) {
    std::fs::create_dir_all(&req.dir).ok();
    let image = Image::new_target_texture(W, H, TextureFormat::Rgba8Unorm, Some(TextureFormat::Rgba8UnormSrgb));
    let h = images.add(image);
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection { fov: 38f32.to_radians(), ..default() }),
        bevy::camera::RenderTarget::Image(h.clone().into()),
        Transform::from_xyz(2.4, 1.35, 3.2).looking_at(Vec3::new(0.0, 0.85, 0.0), Vec3::Y),
        Cam,
    ));
    commands.insert_resource(Target(h));
    let variant = std::env::var("VU_GALLERY_VARIANT").unwrap_or_else(|_| "as1".into());
    lib.load(&variant, &assets);
    let only: Vec<String> = std::env::var("VU_GALLERY_ONLY").map(|s| s.split(',').map(String::from).collect()).unwrap_or_default();
    let mut stages = vec![];
    for (i, n) in db.0.names.iter().enumerate() {
        if !only.is_empty() && !only.contains(n) {
            continue;
        }
        let c = &db.0.clips[i];
        stages.push(Stage::Clip { name: n.clone(), time: c.length * 0.5, tag: "mid" });
        if let Some(r) = c.release {
            if r > 0.0 {
                stages.push(Stage::Clip { name: n.clone(), time: r, tag: "rel" });
            }
        }
    }
    if only.is_empty() || only.iter().any(|o| o == "speeds") {
        stages.push(Stage::Speeds);
    }
    if only.is_empty() || only.iter().any(|o| o == "kits") {
        stages.push(Stage::Kits);
        stages.push(Stage::Backs);
    }
    commands.insert_resource(Gallery { variant, stages, ..default() });
}

fn drive(
    mut commands: Commands,
    mut g: ResMut<Gallery>,
    db: Res<Db>,
    req: Res<GalleryRequest>,
    target: Res<Target>,
    mut vtime: ResMut<Time<Virtual>>,
    assets: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    mut lib: ResMut<Library>,
    rigs: Query<&Rig>,
    mut poses: Query<&mut AthletePose>,
    mut cam: Query<&mut Transform, With<Cam>>,
) {
    vtime.pause();
    let started = *g.started.get_or_insert_with(std::time::Instant::now);
    if started.elapsed().as_secs() > 240 {
        eprintln!("vu_view gallery: timed out");
        std::process::exit(2);
    }
    if !g.spawned {
        let v = g.variant.clone();
        if !lib.is_loaded(&v, &assets) {
            return;
        }
        let roots: Vec<Entity> = (0..5)
            .filter_map(|i| spawn_athlete(&mut commands, &gltfs, &mut lib, &v, KITS[i % 2], 7 + i as i64 * 11, std::env::var("VU_GALLERY_LEFTY").is_ok(), ()))
            .collect();
        g.stage_roots = roots;
        g.spawned = true;
        return;
    }
    if g.stage_roots.iter().any(|e| !rigs.contains(*e)) {
        return;
    }
    let ready = *g.ready_at.get_or_insert_with(std::time::Instant::now);
    if ready.elapsed().as_secs_f32() < 10.0 {
        if let Some(idle) = db.0.id("idle") {
            for (k, e) in g.stage_roots.iter().enumerate() {
                if let Ok(mut p) = poses.get_mut(*e) {
                    p.visible = true;
                    p.pos = Vec3::new(k as f32 * 0.5 - 1.0, 0.0, 0.0);
                    p.clips = vec![PoseClip { clip: idle, weight: 1.0, time: 0.0 }];
                }
            }
        }
        return;
    }
    if g.next >= g.stages.len() {
        g.done_wait += 1;
        if g.done_wait > 40 {
            eprintln!("vu_view gallery: {} images in {}", g.stages.len(), req.dir);
            std::process::exit(0);
        }
        return;
    }
    let w = g.wait;
    g.wait += 1;
    let idx = g.next;
    let roots = g.stage_roots.clone();
    if w == 0 {
        for (k, e) in roots.iter().enumerate() {
            let Ok(mut p) = poses.get_mut(*e) else { continue };
            p.visible = false;
            let _ = k;
        }
        let mut place = |commands: &mut Commands, e: Entity, pos: Vec3, clips: Vec<PoseClip>, scale: f32, yaw: f32| {
            let _ = commands;
            if let Ok(mut p) = poses.get_mut(e) {
                p.pos = pos;
                p.yaw = yaw;
                p.visible = true;
                p.clips = clips;
                p.scale = if std::env::var("VU_GALLERY_LEFTY").is_ok() { Vec3::new(-scale, scale, scale) } else { Vec3::splat(scale) };
            }
        };
        let body_k = 1.0;
        let cam_default = Transform::from_xyz(2.4, 1.35, 3.2).looking_at(Vec3::new(0.0, 0.85, 0.0), Vec3::Y);
        match &g.stages[idx] {
            Stage::Clip { name, time, .. } => {
                let ci = db.0.id(name).unwrap();
                place(&mut commands, roots[0], Vec3::ZERO, vec![PoseClip { clip: ci, weight: 1.0, time: *time }], body_k, 0.0);
                if let Ok(mut c) = cam.single_mut() {
                    *c = cam_default;
                }
            }
            Stage::Speeds => {
                for (k, sp) in [0.0f32, 1.5, 3.0, 5.0, 7.0].iter().enumerate() {
                    let mut st = AthleteState::new(&db.0, &g.variant, 0, 0, 1.68, false, 1);
                    let pv = PlayerView { vel: Vec3::new(0.0, 0.0, *sp), pos: Vec3::ZERO, height: 1.68, ..default() };
                    let inp = Inputs { look: Vec3::new(0.0, 0.0, 50.0), ..default() };
                    for _ in 0..180 {
                        st.update(&db.0, &pv, &inp, 1.0 / 120.0);
                    }
                    let mut clips = vec![];
                    st.pose(&db.0, &mut clips);
                    eprintln!("speed {sp}: blend {:?}", clips.iter().map(|c| (db.0.names[c.clip].as_str(), (c.weight * 100.0).round() / 100.0)).collect::<Vec<_>>());
                    place(&mut commands, roots[k], Vec3::new(k as f32 * 1.5 - 3.0, 0.0, 0.0), clips, 1.0, 0.0);
                }
                if let Ok(mut c) = cam.single_mut() {
                    *c = Transform::from_xyz(0.0, 1.5, 10.5).looking_at(Vec3::new(0.0, 0.9, 0.0), Vec3::Y);
                }
            }
            Stage::Kits | Stage::Backs => {
                let yaw = if matches!(g.stages[idx], Stage::Backs) { std::f32::consts::PI } else { 0.0 };
                for (k, e) in roots.iter().take(4).enumerate() {
                    let idle = db.0.id("idle").unwrap();
                    place(&mut commands, *e, Vec3::new(k as f32 * 1.4 - 2.1, 0.0, 0.0), vec![PoseClip { clip: idle, weight: 1.0, time: 0.0 }], 1.0, yaw);
                }
                if let Ok(mut c) = cam.single_mut() {
                    *c = Transform::from_xyz(0.0, 1.4, 6.0).looking_at(Vec3::new(0.0, 0.9, 0.0), Vec3::Y);
                }
            }
        }
    }
    if w == 5 {
        let name = match &g.stages[idx] {
            Stage::Clip { name, tag, .. } => format!("{name}_{tag}.png"),
            Stage::Speeds => "speeds.png".into(),
            Stage::Kits => "kits.png".into(),
            Stage::Backs => "backs.png".into(),
        };
        let path = format!("{}/{}", req.dir, name);
        commands.spawn(Screenshot::image(target.0.clone())).observe(save_to_disk(path));
    }
    if w == 9 {
        g.next += 1;
        g.wait = 0;
    }
}
