// SPDX-License-Identifier: MPL-2.0

use crate::athlete::*;
use crate::sim::Sim;
use bevy::animation::AnimationTargetId;
use bevy::app::AnimationSystems;
use bevy::gltf::Gltf;
use bevy::mesh::VertexAttributeValues;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::prelude::*;
use bevy::world_serialization::{WorldAssetRoot, WorldInstanceReady};
use std::collections::HashMap;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct BoneAdjust;

#[derive(Resource)]
pub struct Db(pub std::sync::Arc<ClipDb>);

pub struct BodiesPlugin;

impl Plugin for BodiesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Library>()
            .init_resource::<BodySlots>()
            .configure_sets(PostUpdate, BoneAdjust.after(AnimationSystems).before(TransformSystems::Propagate))
            .add_plugins(crate::adjust::AdjustPlugin);
    }
}

pub struct SimBodiesPlugin;

impl Plugin for SimBodiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (spawn_sim_bodies, sync_sim_poses, apply_poses).chain()).add_plugins(crate::adjust::HeldDiscPlugin);
    }
}

#[derive(Resource, Default)]
pub struct Library {
    gltf: HashMap<String, Handle<Gltf>>,
    rigs: HashMap<String, RigInfo>,
    tops: HashMap<String, f32>,
    mats: HashMap<String, Handle<StandardMaterial>>,
}

struct RigInfo {
    nodes: Vec<Option<AnimationNodeIndex>>,
    graph: Handle<AnimationGraph>,
}

impl Library {
    pub fn load(&mut self, variant: &str, assets: &AssetServer) -> &Handle<Gltf> {
        self.gltf.entry(variant.to_string()).or_insert_with(|| assets.load(format!("players/athlete_{variant}.glb")))
    }
    pub fn is_loaded(&self, variant: &str, assets: &AssetServer) -> bool {
        self.gltf.get(variant).is_some_and(|h| assets.is_loaded_with_dependencies(h))
    }
}

#[derive(Resource, Default)]
pub struct BodySlots(pub Vec<Option<(Entity, String)>>);

#[derive(Component)]
pub struct Body(pub usize);

#[derive(Component, Default)]
pub struct AthletePose {
    pub clips: Vec<PoseClip>,
    pub pos: Vec3,
    pub yaw: f32,
    pub visible: bool,
    pub scale: Vec3,
    pub adj: crate::adjust::AdjustIn,
}

#[derive(Component)]
pub struct Rig {
    pub model: Entity,
    pub player: Entity,
    pub nodes: Vec<Option<AnimationNodeIndex>>,
}

#[derive(Component)]
struct ModelSetup {
    root: Entity,
    variant: String,
    kit: Kit,
    number: i64,
    lefty: bool,
}

pub fn spawn_athlete(commands: &mut Commands, gltfs: &Assets<Gltf>, lib: &mut Library, variant: &str, kit: Kit, number: i64, lefty: bool, extra: impl Bundle) -> Option<Entity> {
    let handle = lib.gltf.get(variant)?;
    let scene = gltfs.get(handle)?.default_scene.clone()?;
    let root = commands
        .spawn((Transform::default(), Visibility::Hidden, AthletePose { scale: Vec3::ONE, ..default() }, extra))
        .id();
    commands
        .spawn((WorldAssetRoot(scene), Transform::default(), ModelSetup { root, variant: variant.to_string(), kit, number, lefty }, ChildOf(root)))
        .observe(on_model_ready);
    Some(root)
}

pub const SHIRT_W: f32 = 0.22;
pub const SHIRT_SHARE: f32 = 0.7;
pub const FRONT_SHARE: f32 = 0.5;

pub fn shirt_width(span: f32) -> f32 {
    if (0.15..=0.8).contains(&span) { span * SHIRT_SHARE } else { SHIRT_W }
}

pub const LIFT: f32 = 0.006;
pub const FIT_SHARE: f32 = 0.85;
pub const FIT_BAND: f32 = 0.06;
pub const FIT_FLAT: f32 = 0.03;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShirtFit {
    pub back_z: f32,
    pub front_z: f32,
    pub back_w: f32,
    pub front_w: f32,
}

pub fn shirt_fit(pts: &[Vec3], y: f32) -> Option<ShirtFit> {
    let band: Vec<Vec3> = pts.iter().copied().filter(|p| (p.y - y).abs() <= FIT_BAND && p.x.abs() < 0.4).collect();
    if band.len() < 8 {
        return None;
    }
    let back_z = band.iter().map(|p| p.z).fold(f32::INFINITY, f32::min);
    let front_z = band.iter().map(|p| p.z).fold(f32::NEG_INFINITY, f32::max);
    let width = |keep: &dyn Fn(&Vec3) -> bool| {
        let xs: Vec<f32> = band.iter().filter(|p| keep(p)).map(|p| p.x).collect();
        let lo = xs.iter().copied().fold(f32::INFINITY, f32::min);
        let hi = xs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        if xs.len() >= 2 { hi - lo } else { 0.0 }
    };
    let back_w = width(&|p| p.z <= back_z + FIT_FLAT);
    let front_w = width(&|p| p.z >= front_z - FIT_FLAT);
    let sane = (-0.35..=-0.03).contains(&back_z) && (0.03..=0.35).contains(&front_z) && (0.06..=0.6).contains(&back_w) && (0.03..=0.6).contains(&front_w);
    sane.then_some(ShirtFit { back_z, front_z, back_w, front_w })
}

fn is_upper(name: &str) -> bool {
    matches!(name, "LowerBack" | "Spine" | "Spine1" | "Neck" | "Neck1" | "Head")
        || name.contains("Shoulder") || name.contains("Arm") || name.contains("Hand") || name.contains("Finger") || name.contains("Thumb")
}

fn rgb(c: [f32; 3]) -> Color {
    Color::srgb(c[0], c[1], c[2])
}

#[allow(clippy::too_many_arguments)]
fn on_model_ready(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    setups: Query<&ModelSetup>,
    children: Query<&Children>,
    names: Query<&Name>,
    mesh_mats: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    targets: Query<&AnimationTargetId>,
    mut players: Query<&mut AnimationPlayer>,
    mut lib: ResMut<Library>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    transforms: Query<(&Transform, Option<&ChildOf>)>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    db: Res<Db>,
) {
    let model = ready.entity;
    let Ok(setup) = setups.get(model) else { return };
    let (root, variant, kit, number, lefty) = (setup.root, setup.variant.clone(), setup.kit, setup.number, setup.lefty);
    let mut player_e = None;
    let mut jersey: Vec<Vec3> = vec![];
    let hair = hair_tint(&variant);
    let skin = skin_tint(&variant);
    for e in children.iter_descendants(model) {
        if players.contains(e) {
            player_e = Some(e);
        }
        let Ok((mesh, mh)) = mesh_mats.get(e) else { continue };
        commands.entity(e).insert(NoFrustumCulling);
        let n = names.get(e).map(|n| n.as_str()).unwrap_or("").to_string();
        if std::env::var("VU_DEBUG_NAMES").is_ok() {
            eprintln!("athlete {variant}: mesh entity {n:?}");
        }
        let is_body = n.ends_with(".body");
        if is_body && !lib.tops.contains_key(&variant) {
            if let Some(VertexAttributeValues::Float32x3(v)) = meshes.get(&mesh.0).and_then(|m| m.attribute(Mesh::ATTRIBUTE_POSITION)) {
                let top = v.iter().map(|p| p[1]).fold(0.0f32, f32::max);
                lib.tops.insert(variant.clone(), top);
            }
        }
        if n.contains("Jersey") {
            if let Some(VertexAttributeValues::Float32x3(v)) = meshes.get(&mesh.0).and_then(|m| m.attribute(Mesh::ATTRIBUTE_POSITION)) {
                jersey.extend(v.iter().map(|p| Vec3::from_array(*p)));
            }
        }
        let is_hair = HAIR_NODES.iter().any(|h| n.contains(h));
        if let Some(mut m) = mats.get_mut(&mh.0) {
            m.alpha_mode = if is_hair || n.contains("eyebrow") || n.contains("eyelash") { AlphaMode::Mask(0.5) } else { AlphaMode::Opaque };
        }
        let dye = |lib: &mut Library, mats: &mut Assets<StandardMaterial>, key: String, mk: &dyn Fn() -> StandardMaterial| {
            lib.mats.entry(key).or_insert_with(|| mats.add(mk())).clone()
        };
        let new_mat = if is_hair && hair.is_some() {
            let base = mats.get(&mh.0).cloned();
            let t = hair.unwrap();
            base.map(|b| dye(&mut lib, &mut mats, format!("hair/{variant}/{n}"), &|| StandardMaterial { base_color: rgb(t), ..b.clone() }))
        } else if is_body && skin.is_some() {
            let base = mats.get(&mh.0).cloned();
            let t = skin.unwrap();
            base.map(|b| dye(&mut lib, &mut mats, format!("skin/{variant}"), &|| StandardMaterial { base_color: rgb(t), ..b.clone() }))
        } else {
            let c = if n.contains("Jersey") {
                Some(kit.jersey)
            } else if n.contains("Shorts") {
                Some(kit.shorts)
            } else if n.contains("Sleeves") || n.contains("Headband") {
                Some(kit.sleeves)
            } else {
                None
            };
            c.map(|c| dye(&mut lib, &mut mats, format!("kit/{c:?}"), &|| StandardMaterial { base_color: rgb(c), perceptual_roughness: 0.85, ..default() }))
        };
        let mut chosen = new_mat.unwrap_or_else(|| mh.0.clone());
        if lefty {
            let key = format!("lefty/{:?}", chosen.id());
            let src = mats.get(&chosen).cloned();
            if let Some(src) = src {
                chosen = lib.mats.entry(key).or_insert_with(|| mats.add(StandardMaterial { cull_mode: Some(bevy::render::render_resource::Face::Front), ..src })).clone();
            }
        }
        commands.entity(e).insert(MeshMaterial3d(chosen));
    }
    let Some(player_e) = player_e else {
        warn!("athlete {variant}: no AnimationPlayer in the scene");
        return;
    };
    if !lib.rigs.contains_key(&variant) {
        let Some(gltf) = lib.gltf.get(&variant).and_then(|h| gltfs.get(h)) else { return };
        let mut graph = AnimationGraph::new();
        for e in children.iter_descendants(model) {
            if let (Ok(id), Ok(n)) = (targets.get(e), names.get(e)) {
                if !is_upper(n.as_str()) {
                    graph.add_target_to_mask_group(*id, 0);
                }
            }
        }
        let mut nodes = vec![];
        for (ci, name) in db.0.names.iter().enumerate() {
            let _ = ci;
            let mask = if name.starts_with("catch") { 1 } else { 0 };
            nodes.push(gltf.named_animations.get(name.as_str()).map(|h| graph.add_clip_with_mask(h.clone(), mask, 1.0, graph.root)));
            if nodes.last().unwrap().is_none() {
                warn!("athlete {variant}: clip {name} missing");
            }
        }
        lib.rigs.insert(variant.clone(), RigInfo { nodes, graph: graphs.add(graph) });
    }
    let info = &lib.rigs[&variant];
    if let Ok(mut player) = players.get_mut(player_e) {
        for n in info.nodes.iter().flatten() {
            player.play(*n).set_weight(0.0).pause();
        }
    }
    commands.entity(player_e).insert(AnimationGraphHandle(info.graph.clone()));
    let spine = children.iter_descendants(model).find(|e| names.get(*e).is_ok_and(|n| n.as_str() == "Spine1"));
    if let (Some(spine), true) = (spine, number > 0) {
        let mut rest = Transform::IDENTITY;
        let mut e = spine;
        while e != model {
            let Ok((t, parent)) = transforms.get(e) else { break };
            rest = *t * rest;
            let Some(p) = parent else { break };
            e = p.parent();
        }
        let back_h = rest.translation.y;
        let inv = rest.to_matrix().inverse();
        let rest_of = |name: &str| {
            let b = children.iter_descendants(model).find(|e| names.get(*e).is_ok_and(|n| n.as_str() == name))?;
            let mut t = Transform::IDENTITY;
            let mut e = b;
            while e != model {
                let Ok((tf, parent)) = transforms.get(e) else { break };
                t = *tf * t;
                e = parent?.parent();
            }
            Some(t.translation)
        };
        let shirt_w = match (rest_of("LeftArm"), rest_of("RightArm")) {
            (Some(l), Some(r)) => shirt_width(l.distance(r)),
            _ => SHIRT_W,
        };
        let fit = shirt_fit(&jersey, back_h - 0.02).unwrap_or(ShirtFit { back_z: -0.14, front_z: 0.14, back_w: shirt_w, front_w: shirt_w });
        if std::env::var("VU_DEBUG_NAMES").is_ok() {
            eprintln!("athlete {variant}: shirt fit {fit:?} ({} vertices, shoulders' width {shirt_w:.3})", jersey.len());
        }
        for side in [-1.0f32, 1.0] {
            let text = number.to_string();
            let l = crate::label3d::Label3d {
                font_size: if side < 0.0 { 96.0 } else { 48.0 },
                pixel_size: 0.0028,
                outline_size: 6.0,
                modulate: rgb(kit.number),
                outline: rgb(kit.outline),
                double_sided: false,
                max_width: if side < 0.0 { fit.back_w * FIT_SHARE } else { (fit.front_w * FIT_SHARE).min(fit.back_w * FIT_SHARE * FRONT_SHARE) },
                ..crate::label3d::Label3d::new(&text)
            };
            let z = if side < 0.0 { fit.back_z - LIFT } else { fit.front_z + LIFT };
            let want = Transform::from_xyz(0.0, back_h - 0.02, z)
                .with_rotation(Quat::from_rotation_y(if side < 0.0 { std::f32::consts::PI } else { 0.0 }));
            let local = Transform::from_matrix(inv * want.to_matrix()).with_scale(Vec3::new(if lefty { -1.0 } else { 1.0 }, 1.0, 1.0));
            let q = crate::label3d::spawn(&mut commands, &mut images, &mut meshes, &mut mats, &l);
            commands.entity(q).insert((local, NoFrustumCulling, ChildOf(spine)));
        }
    }
    commands.entity(root).insert(Rig { model, player: player_e, nodes: info.nodes.clone() });
    match crate::skel::BoneRig::build(model, &children, &names, &transforms) {
        Some(b) => {
            commands.entity(root).insert(b);
        }
        None => warn!("athlete {variant}: the bone rig was not found"),
    }
}

fn spawn_sim_bodies(
    mut commands: Commands,
    mut sim: NonSendMut<Sim>,
    mut lib: ResMut<Library>,
    mut slots: ResMut<BodySlots>,
    assets: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
) {
    let n = sim.bodies.len();
    if slots.0.len() < n {
        slots.0.resize(n, None);
    }
    while slots.0.len() > n {
        if let Some((e, _)) = slots.0.pop().flatten() {
            commands.entity(e).despawn();
        }
    }
    for id in 0..n {
        let variant = sim.bodies[id].variant.clone();
        let kit = sim.bodies[id].kit;
        let key = format!("{variant}/{}/{}/{:?}/{:?}", sim.bodies[id].lefty, sim.bodies[id].number, kit.jersey, kit.shorts);
        if slots.0[id].as_ref().is_some_and(|(_, v)| *v == key) {
            if sim.bodies[id].model_top == 0.0 {
                if let Some(&t) = lib.tops.get(&variant) {
                    let (h, l) = (sim.bodies[id].drawn_h, sim.bodies[id].lefty);
                    sim.bodies[id].model_top = t;
                    sim.bodies[id].set_body(h, l);
                }
            }
            continue;
        }
        lib.load(&variant, &assets);
        if !lib.is_loaded(&variant, &assets) {
            continue;
        }
        if let Some((old, _)) = slots.0[id].take() {
            commands.entity(old).despawn();
        }
        if let Some(e) = spawn_athlete(&mut commands, &gltfs, &mut lib, &variant, kit, sim.bodies[id].number, sim.bodies[id].lefty, Body(id)) {
            slots.0[id] = Some((e, key));
        }
    }
}

fn sync_sim_poses(sim: NonSend<Sim>, db: Res<Db>, time: Res<Time<Fixed>>, vtime: Res<Time<Virtual>>, mut bodies: Query<(&Body, &mut AthletePose)>) {
    let a = if vtime.is_paused() { 1.0 } else { time.overstep_fraction() };
    for (b, mut pose) in &mut bodies {
        let Some(s) = sim.bodies.get(b.0) else { continue };
        pose.pos = s.prev_pos.lerp(s.pos, a);
        pose.yaw = s.yaw;
        pose.visible = s.visible;
        let k = s.body_k;
        pose.scale = Vec3::new(if s.lefty { -k } else { k }, k, k);
        pose.adj = s.adj.clone();
        let mut clips = std::mem::take(&mut pose.clips);
        s.pose(&db.0, &mut clips);
        pose.clips = clips;
    }
}

pub fn apply_poses(
    mut roots: Query<(&Rig, &AthletePose, &mut Transform, &mut Visibility)>,
    mut models: Query<&mut Transform, Without<Rig>>,
    mut players: Query<&mut AnimationPlayer>,
) {
    for (rig, pose, mut t, mut vis) in &mut roots {
        t.translation = pose.pos;
        t.rotation = Quat::from_rotation_y(pose.yaw);
        *vis = if pose.visible { Visibility::Inherited } else { Visibility::Hidden };
        if let Ok(mut m) = models.get_mut(rig.model) {
            m.scale = pose.scale;
        }
        let Ok(mut player) = players.get_mut(rig.player) else { continue };
        for n in rig.nodes.iter().flatten() {
            if let Some(a) = player.animation_mut(*n) {
                a.set_weight(0.0);
            }
        }
        for c in &pose.clips {
            if let Some(Some(n)) = rig.nodes.get(c.clip) {
                if let Some(a) = player.animation_mut(*n) {
                    a.set_weight(c.weight);
                    a.seek_to(c.time);
                }
            }
        }
    }
}

#[cfg(test)]
mod shirt_tests {
    use super::*;
    use crate::label3d::fit_pixel;

    #[test]
    fn shirt_numbers_fit_inside_the_shirt() {
        assert!((shirt_width(0.34) - 0.238).abs() < 1e-4);
        assert_eq!(shirt_width(0.0), SHIRT_W);
        assert_eq!(shirt_width(3.0), SHIRT_W);
        let room = shirt_width(0.34);
        let px = fit_pixel(0.0028, 126, room);
        assert!(126.0 * px <= room + 1e-6 && px < 0.0028);
        assert_eq!(fit_pixel(0.0028, 60, room), 0.0028);
        assert_eq!(fit_pixel(0.0028, 400, 0.0), 0.0028, "no limit asked: as it was");
        assert!(70.0 * fit_pixel(0.0028, 70, room * FRONT_SHARE) <= room * FRONT_SHARE + 1e-6);
    }

    #[test]
    fn the_numbers_sit_on_the_shirts_surface() {
        let mut pts = vec![];
        for k in 0..72 {
            let a = k as f32 * std::f32::consts::TAU / 72.0;
            for y in [1.15, 1.2, 1.25, 1.3] {
                pts.push(Vec3::new(0.18 * a.cos(), y, 0.11 * a.sin()));
            }
        }
        let f = shirt_fit(&pts, 1.22).expect("a shirt there");
        assert!((f.back_z + 0.11).abs() < 1e-3 && (f.front_z - 0.11).abs() < 1e-3, "{f:?}");
        assert!(f.back_w > 0.2 && f.back_w < 0.26, "{f:?}");
        assert!((f.back_w - f.front_w).abs() < 1e-3);
        assert!(f.back_w * FIT_SHARE < 0.36 * 0.6);
        assert!(f.back_z - LIFT < f.back_z && f.back_z - LIFT > f.back_z - 0.01);
        assert_eq!(shirt_fit(&pts, 2.0), None);
        assert_eq!(shirt_fit(&[], 1.2), None);
    }
}
