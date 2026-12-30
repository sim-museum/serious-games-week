// SPDX-License-Identifier: MPL-2.0

use crate::geom::*;
use crate::world::SceneCfg;
use bevy::prelude::*;
use vu_gd::rng::GdRng;
use vu_sim::field::HALF_W;

pub const SIDE: f32 = -1.0;
pub const TEAM_AREA: f32 = 4.5;
const BOARDS: f32 = 8.0;
const TENTS: f32 = 11.0;
const STANDS: f32 = 14.0;
const ROWS: i32 = 9;
const ROW_DEPTH: f32 = 0.85;
const ROW_RISE: f32 = 0.45;
const STANDS_LENGTH: f32 = 76.0;
const SEAT: f32 = 0.55;

fn as_linear(c: Color) -> Color {
    let c = c.to_srgba();
    Color::linear_rgb(c.red, c.green, c.blue)
}

fn shirts() -> [Color; 8] {
    [
        Color::srgb(0.9, 0.9, 0.92),
        Color::srgb(0.15, 0.2, 0.45),
        Color::srgb(0.5, 0.1, 0.14),
        Color::srgb(0.1, 0.1, 0.1),
        Color::srgb(0.85, 0.75, 0.2),
        Color::srgb(0.3, 0.55, 0.8),
        Color::srgb(0.75, 0.3, 0.2),
        Color::srgb(0.35, 0.5, 0.3),
    ]
}
fn skin() -> [Color; 4] {
    [Color::srgb(0.93, 0.78, 0.65), Color::srgb(0.82, 0.64, 0.48), Color::srgb(0.6, 0.42, 0.3), Color::srgb(0.38, 0.25, 0.18)]
}

#[derive(Component)]
pub struct StadiumRoot;

#[derive(Resource)]
pub struct Crowd(pub usize);

pub struct StadiumPlugin;

impl Plugin for StadiumPlugin {
fn build(&self, app: &mut App) {
        app.add_systems(Startup, build);
    }
}


fn bx(commands: &mut Commands, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>, kids: &mut Vec<Entity>, size: Vec3, at: Vec3, c: Color) -> Entity {
    let e = commands
        .spawn((Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))), MeshMaterial3d(mats.add(mat(c, 0.9))), Transform::from_translation(at)))
        .id();
    kids.push(e);
    e
}


fn build(mut commands: Commands, cfg: Res<SceneCfg>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>) {
    let mut rng = GdRng::with_seed(1977);
    let hw = HALF_W as f32;
    let vis = if cfg.pickup { Visibility::Hidden } else { Visibility::Inherited };
    let root = commands.spawn((Transform::default(), vis, StadiumRoot)).id();
    let shirts = shirts();
    let skin = skin();
    let mut bodies = Builder::default();
    let mut heads = Builder::default();
    let capsule = Shape::capsule(0.2, 1.4, 8, 2);
    let head = Shape::ellipsoid(0.11, 0.12, 8, 4);
    let mut kids: Vec<Entity> = vec![];
    let words = ["ULTIMATE", "SPIRIT OF THE GAME", "ULTIMATE", "SEVEN ON SEVEN", "ULTIMATE"];
    for k in 0..5 {
        let x = -40.0 + k as f32 * 20.0;
        let z = SIDE * (hw + BOARDS);
        bx(&mut commands, &mut meshes, &mut mats, &mut kids, Vec3::new(16.0, 0.9, 0.12), Vec3::new(x, 0.45, z), Color::srgb(0.08, 0.1, 0.22));
        let l = crate::label3d::Label3d { font_size: 64.0, pixel_size: 0.012, modulate: Color::srgb(0.95, 0.95, 0.95), outline_size: 0.0, ..crate::label3d::Label3d::new(words[k]) };
        let e = crate::label3d::spawn(&mut commands, &mut images, &mut meshes, &mut mats, &l);
        commands.entity(e).insert(Transform::from_xyz(x, 0.47, z - SIDE * 0.07));
        kids.push(e);
    }
    let prism = meshes.add(Shape::prism(Vec3::new(3.0, 0.6, 3.0)).into_mesh());
    for x in [-20.0f32, -4.0, 14.0, 26.0] {
        let colour = if x != -4.0 { Color::srgb(0.92, 0.92, 0.95) } else { Color::srgb(0.2, 0.3, 0.6) };
        let at = Vec3::new(x, 0.0, SIDE * (hw + TENTS));
        let e = commands.spawn((Mesh3d(prism.clone()), MeshMaterial3d(mats.add(mat(colour, 0.9))), Transform::from_translation(at + Vec3::Y * 2.4))).id();
        kids.push(e);
        let s = 3.0;
        for dx in [-1.0f32, 1.0] {
            for dz in [-1.0f32, 1.0] {
                bx(&mut commands, &mut meshes, &mut mats, &mut kids, Vec3::new(0.05, 2.1, 0.05), at + Vec3::new(dx * s * 0.47, 1.05, dz * s * 0.47), Color::srgb(0.7, 0.7, 0.72));
            }
        }
    }
    let mut people = 0usize;
    for r in 0..ROWS {
        let z = SIDE * (hw + STANDS + r as f32 * ROW_DEPTH);
        let y = r as f32 * ROW_RISE;
        bx(&mut commands, &mut meshes, &mut mats, &mut kids, Vec3::new(STANDS_LENGTH, ROW_RISE, ROW_DEPTH), Vec3::new(0.0, y + ROW_RISE * 0.5, z), Color::srgb(0.55, 0.56, 0.58));
        let n = (STANDS_LENGTH / SEAT) as i32;
        for i in 0..n {
            if rng.randf() < 0.22 {
                continue;
            }
            let x = -STANDS_LENGTH * 0.5 + (i as f32 + 0.5) * SEAT + rng.randf_range(-0.08, 0.08) as f32;
            let shirt = shirts[(rng.randi() % shirts.len() as i64) as usize];
            let at = Vec3::new(x, y + ROW_RISE, z);
            let body_h = 1.05 - 0.22;
            bodies.add(&capsule, Mat3::from_diagonal(Vec3::new(1.0, body_h / 1.4, 1.0)), at + Vec3::Y * body_h * 0.5, as_linear(shirt));
            let sk = skin[(rng.randi() % skin.len() as i64) as usize];
            heads.add(&head, Mat3::IDENTITY, at + Vec3::Y * (body_h + 0.1), as_linear(sk));
            people += 1;
        }
    }
    bx(
        &mut commands, &mut meshes, &mut mats, &mut kids,
        Vec3::new(STANDS_LENGTH, ROWS as f32 * ROW_RISE + 1.2, 0.3),
        Vec3::new(0.0, (ROWS as f32 * ROW_RISE + 1.2) * 0.5, SIDE * (hw + STANDS + ROWS as f32 * ROW_DEPTH + 0.2)),
        Color::srgb(0.3, 0.32, 0.36),
    );
    let m = mats.add(vcol(0.9));
    kids.push(commands.spawn((Mesh3d(meshes.add(bodies.build())), MeshMaterial3d(m.clone()), Transform::default())).id());
    kids.push(commands.spawn((Mesh3d(meshes.add(heads.build())), MeshMaterial3d(m), Transform::default())).id());
    commands.entity(root).add_children(&kids);
    commands.insert_resource(Crowd(people));
    eprintln!("vu_view: stadium crowd {people} spectators");
}
