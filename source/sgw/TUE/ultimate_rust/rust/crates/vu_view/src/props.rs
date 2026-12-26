// SPDX-License-Identifier: MPL-2.0

use crate::geom::{unlit, vcol, Builder, Shape};
use crate::input::Human;
use crate::sim::{gd, Sim};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use vu_sim::match_::consts::{self as k, Phase};
use vu_sim::var::Var;

const TARGET_COLOUR: Color = Color::srgba(0.3, 1.0, 0.4, 1.0);
const OOB_COLOUR: Color = Color::srgba(1.0, 0.2, 0.15, 0.85);
const SIZE_EASE: f32 = 9.0;
pub const LIMIT_COLOUR: Color = Color::srgba(1.0, 0.6, 0.1, 0.95);
const ARROW_COLOUR: Color = Color::srgba(0.2, 0.5, 1.0, 0.85);
const ARROW_MAX: f32 = 12.0;

pub struct PropsPlugin;

impl Plugin for PropsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(Update, (update_drill, update_markers, update_players, update_catch_ring, update_live_rings));
    }
}

#[derive(Component)]
struct Basket;
#[derive(Component)]
struct TargetMarker;
#[derive(Component)]
struct RecvMarker;
#[derive(Component)]
struct CatchRing {
    mats: [Handle<StandardMaterial>; 2],
    shown: Option<bool>,
}
#[derive(Component)]
struct LiveRing {
    on: Option<(usize, bool)>,
}

#[derive(Resource)]
struct Props {
    target_mat: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    post: Handle<StandardMaterial>,
    edge: Handle<StandardMaterial>,
    cube: Handle<Mesh>,
    walls: Vec<[Entity; 3]>,
    rings: Vec<(Entity, Handle<StandardMaterial>)>,
    arrows: Vec<(Entity, Handle<Mesh>)>,
    feet: Vec<(Entity, Handle<StandardMaterial>)>,
    feet_meshes: Vec<((u8, u8, u8), Handle<Mesh>)>,
    pulses: Vec<((u8, u8, u8), usize, Entity, Handle<StandardMaterial>, f32)>,
    pulse_mesh: Option<Handle<Mesh>>,
}

fn blend(c: Color) -> StandardMaterial {
    StandardMaterial { alpha_mode: AlphaMode::Blend, cull_mode: None, fog_enabled: false, ..unlit(c) }
}

fn build(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let metal = Color::srgb(0.75, 0.77, 0.8);
    let band = Color::srgb(1.0, 0.55, 0.1);
    let (low, top) = (k::BASKET_LOW as f32, k::BASKET_TOP as f32);
    let mut b = Builder::default();
    for (t, bt, h, y, c) in [(0.03, 0.03, 1.5, 0.75, metal), (0.3, 0.27, 0.22, low, metal), (0.27, 0.27, 0.05, top + 0.05, band)] {
        b.add(&Shape::cylinder(t, bt, h, 32, true), Mat3::IDENTITY, Vec3::new(0.0, y, 0.0), c);
    }
    let chain = Shape::cylinder(0.008, 0.008, top - low - 0.1, 6, true);
    for i in 0..12 {
        let a = std::f32::consts::TAU * i as f32 / 12.0;
        b.add(&chain, Mat3::IDENTITY, Vec3::new(a.cos() * 0.2, (top + low) * 0.5 + 0.05, a.sin() * 0.2), metal);
    }
    commands.spawn((Basket, Mesh3d(meshes.add(b.build())), MeshMaterial3d(mats.add(vcol(1.0))), Transform::default(), Visibility::Hidden));
    let target_mat = mats.add(blend(TARGET_COLOUR));
    commands
        .spawn((
            TargetMarker,
            crate::headset::Overlay("target ring"),
            Mesh3d(meshes.add(Torus::new(0.8, 1.0))),
            MeshMaterial3d(target_mat.clone()),
            Transform::from_scale(Vec3::new(1.0, 0.1, 1.0)),
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
        ))
        .with_children(|p| {
            for (i, o, a) in [(1.5, 1.7, 0.7), (2.3, 2.45, 0.45)] {
                p.spawn((
                    Mesh3d(meshes.add(Torus::new(i, o))),
                    MeshMaterial3d(mats.add(blend(Color::srgba(0.3, 1.0, 0.4, a)))),
                    Transform::default(),
                    bevy::light::NotShadowCaster,
                ));
            }
        });
    let mut cone = Builder::default();
    cone.add(&Shape::cylinder(0.35, 0.0, 0.5, 24, true), Mat3::IDENTITY, Vec3::ZERO, Color::WHITE);
    commands.spawn((
        RecvMarker,
        crate::headset::Overlay("receiver cone"),
        Mesh3d(meshes.add(cone.build())),
        MeshMaterial3d(mats.add(StandardMaterial { fog_enabled: false, ..unlit(Color::srgb(1.0, 0.9, 0.2)) })),
        Transform::default(),
        Visibility::Hidden,
        bevy::light::NotShadowCaster,
    ));
    let ring_mats = [mats.add(StandardMaterial { fog_enabled: false, ..unlit(Color::srgb(0.2, 0.95, 0.3)) }), mats.add(StandardMaterial { fog_enabled: false, ..unlit(Color::srgb(1.0, 0.2, 0.15)) })];
    commands.spawn((
        Mesh3d(meshes.add(Torus::new((k::BK_CLEAR - 0.1) as f32, k::BK_CLEAR as f32))),
        MeshMaterial3d(ring_mats[0].clone()),
        CatchRing { mats: ring_mats.clone(), shown: None },
        crate::headset::Overlay("breakaway catch ring"),
        Transform::from_scale(Vec3::new(1.0, 0.15, 1.0)),
        Visibility::Hidden,
        bevy::light::NotShadowCaster,
    ));
    let ring_mesh = meshes.add(Torus::new((k::BK_CLEAR - 0.1) as f32, k::BK_CLEAR as f32));
    for _ in 0..6 {
        commands.spawn((
            Mesh3d(ring_mesh.clone()),
            MeshMaterial3d(ring_mats[0].clone()),
            LiveRing { on: None },
            crate::headset::Overlay("open/covered receiver rings"),
            Transform::from_scale(Vec3::new(1.0, 0.15, 1.0)),
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
        ));
    }
    let glass = mats.add(StandardMaterial { alpha_mode: AlphaMode::Blend, cull_mode: None, ..crate::geom::mat(Color::srgba(0.6, 0.85, 1.0, 0.28), 1.0) });
    let post = mats.add(crate::geom::mat(Color::srgb(0.8, 0.95, 1.0), 1.0));
    let edge = mats.add(StandardMaterial { fog_enabled: false, ..unlit(Color::srgb(0.8, 0.95, 1.0)) });
    commands.insert_resource(Props { target_mat, glass, post, edge, cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)), walls: vec![], rings: vec![], arrows: vec![], feet: vec![], feet_meshes: vec![], pulses: vec![], pulse_mesh: None });
}

fn update_drill(
    mut commands: Commands,
    sim: NonSendMut<Sim>,
    mut props: ResMut<Props>,
    mut basket: Query<(&mut Transform, &mut Visibility), With<Basket>>,
    mut walls: Query<(&mut Transform, &mut Visibility), Without<Basket>>,
    mut mat_of: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let m = &mut sim.into_inner().m;
    let on = m.practice == "throw";
    let has = m.tp_basket();
    if let Ok((mut t, mut v)) = basket.single_mut() {
        *v = if on && has { Visibility::Inherited } else { Visibility::Hidden };
        t.translation = gd(m.basket);
    }
    while props.walls.len() < m.walls.len() {
        let cube = props.cube.clone();
        let mut mk = |mat: &Handle<StandardMaterial>| commands.spawn((Mesh3d(cube.clone()), MeshMaterial3d(mat.clone()), Transform::default(), Visibility::Hidden, crate::headset::Overlay("throw practice glass walls"))).id();
        let w = mk(&props.glass);
        let e = mk(&props.edge);
        let l = mk(&props.edge);
        props.walls.push([w, e, l]);
    }
    for i in 0..props.walls.len() {
        let [w, e, l] = props.walls[i];
        if !(on && i < m.walls.len()) {
            for x in [w, e, l] {
                if let Ok((_, mut v)) = walls.get_mut(x) {
                    *v = Visibility::Hidden;
                }
            }
            continue;
        }
        let wd = m.walls.at(i as i64).dict();
        let size = gd(wd.at("size").v3());
        let c = gd(wd.at("c").v3());
        let rot = Quat::from_rotation_y(wd.at("yaw").f() as f32);
        let post = wd.get("post", false).b();
        let mut put = |x: Entity, at: Vec3, sc: Vec3, vis: bool| {
            if let Ok((mut t, mut v)) = walls.get_mut(x) {
                t.translation = c + rot * at;
                t.rotation = rot;
                t.scale = sc;
                *v = if vis { Visibility::Inherited } else { Visibility::Hidden };
            }
        };
        let es = Vec3::new(size.x + 0.04, 0.06, size.z + 0.04);
        put(w, Vec3::ZERO, size, true);
        put(e, Vec3::new(0.0, size.y * 0.5, 0.0), es, !post);
        put(l, Vec3::new(0.0, -size.y * 0.5, 0.0), es, !post && c.y - size.y * 0.5 > 0.05);
        if let Ok(mut mm) = mat_of.get_mut(w) {
            mm.0 = if post { props.post.clone() } else { props.glass.clone() };
        }
    }
}

fn update_markers(
    sim: NonSendMut<Sim>,
    human: Option<Res<Human>>,
    hud: Res<crate::play_hud::PlayHud>,
    ui: Option<NonSend<crate::ui::Ui>>,
    props: Res<Props>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut target: Query<(&mut Transform, &mut Visibility), (With<TargetMarker>, Without<RecvMarker>)>,
    mut recv: Query<(&mut Transform, &mut Visibility), (With<RecvMarker>, Without<TargetMarker>)>,
    cam: Option<Res<crate::camera::CameraRig>>,
    time: Res<Time<Real>>,
    mut size_now: Local<Option<f32>>,
) {
    let m = &mut sim.into_inner().m;
    let replaying = ui.as_deref().is_some_and(|u| u.replay.playing);
    let (Ok((mut tt, mut tv)), Ok((mut rt, mut rv))) = (target.single_mut(), recv.single_mut()) else { return };
    let aiming = hud.aiming && hud.pad_on;
    let pull = m.pull_aiming && m.pull_self && m.pull_spot.x.is_finite();
    if let Some(mut mm) = mats.get_mut(&props.target_mat) {
        mm.base_color = if hud.oob_warn && aiming {
            OOB_COLOUR
        } else if hud.aim_limit && aiming {
            LIMIT_COLOUR
        } else {
            TARGET_COLOUR
        };
    }
    let flying = cam.as_deref().and_then(|c| c.target_spot).filter(|_| !(pull || aiming));
    let show = !replaying && (pull || aiming || flying.is_some());
    *tv = if show { Visibility::Inherited } else { Visibility::Hidden };
    *rv = Visibility::Hidden;
    let two = m.two_players();
    let off = m.offence;
    let Some(h) = human.as_deref() else { return };
    if let Some(f) = flying {
        tt.translation = f;
    }
    if !show || flying.is_some() {
        if !replaying {
            let dp = if two && h.pad.team_of(m) == off { &h.pad2 } else { &h.pad };
            if let Some(p) = dp.def_pick {
                *rv = Visibility::Inherited;
                rt.translation = gd(m.pl[p].pos) + Vec3::new(0.0, 2.7, 0.0);
            }
        }
        return;
    }
    if pull {
        tt.translation = Vec3::new(m.pull_spot.x, 0.08, m.pull_spot.z);
        return;
    }
    tt.translation = Vec3::new(hud.aim.x, 0.08, hud.aim.z);
    let want = hud.aim_size.clamp(0.2, 1.0);
    let now = size_now.get_or_insert(want);
    *now += (want - *now) * (1.0 - (-time.delta_secs() * SIZE_EASE).exp());
    tt.scale = Vec3::new(*now, 0.1, *now);
    let op = if two && h.pad.team_of(m) != off { &h.pad2 } else { &h.pad };
    let to = if op.snapped.is_some() {
        op.snapped
    } else if op.snapped_spot || (m.practice == "throw" && m.tp_basket()) {
        None
    } else {
        m.nearest_(off, hud.aim, m.holder)
    };
    if let Some(p) = to {
        *rv = Visibility::Inherited;
        rt.translation = gd(m.pl[p].pos) + Vec3::new(0.0, 2.7, 0.0);
    }
}

pub fn arrow_mesh(a: Vec3, b: Vec3) -> Mesh {
    let mut bd = Builder::default();
    let mut f = Vec3::new(b.x - a.x, 0.0, b.z - a.z);
    let mut n = f.length();
    if n >= 1.5 {
        f /= n;
        let mut b = b;
        if n > ARROW_MAX {
            b = a + f * ARROW_MAX;
            n = ARROW_MAX;
        }
        let side = f.cross(Vec3::Y);
        let y = Vec3::new(0.0, 0.07, 0.0);
        let s0 = Vec3::new(a.x, 0.0, a.z) + f * 0.9 + y;
        let head = (1.2f32).min(n * 0.4);
        let s1 = Vec3::new(b.x, 0.0, b.z) - f * head + y;
        let tip = Vec3::new(b.x, 0.0, b.z) + y;
        let (w, hw) = (0.12, 0.55);
        let v = [s0 - side * w, s0 + side * w, s1 + side * w, s0 - side * w, s1 + side * w, s1 - side * w, s1 - side * hw, s1 + side * hw, tip];
        for t in v.chunks(3) {
            bd.tri([t[0], t[1], t[2]], [Color::WHITE; 3], Some(Vec3::Y));
        }
    }
    if bd.is_empty() {
        return Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, Vec::<[f32; 3]>::new())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, Vec::<[f32; 3]>::new())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, Vec::<[f32; 2]>::new())
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, Vec::<[f32; 4]>::new());
    }
    bd.build()
}

fn update_players(
    mut commands: Commands,
    sim: NonSendMut<Sim>,
    ui: Option<NonSend<crate::ui::Ui>>,
    mut props: ResMut<Props>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut vis: Query<(&mut Transform, &mut Visibility)>,
    human: Option<Res<crate::input::Human>>,
    mut mesh_of: Query<&mut Mesh3d>,
) {
    use crate::control_ring as cr;
    let m = &mut sim.into_inner().m;
    let replaying = ui.as_deref().is_some_and(|u| u.replay.playing);
    let intro = ui.as_deref().is_some_and(|u| u.intro.is_some());
    let feet = if crate::netplay::not_joiner() { human.as_deref().map(|h| crate::pick::feet_marks(h, m)).unwrap_or_default() } else { crate::netplay::joiner_feet() };
    let shown = !intro && !replaying;
    if props.pulse_mesh.is_none() {
        props.pulse_mesh = Some(meshes.add(cr::pulse_mesh()));
    }
    for &(_, c) in &feet {
        if !props.feet_meshes.iter().any(|x| x.0 == c) {
            let h = meshes.add(cr::ring_mesh(c));
            props.feet_meshes.push((c, h));
        }
    }
    while props.feet.len() < m.pl.len() {
        let mh = mats.add(blend(Color::WHITE));
        let e = commands
            .spawn((
                Mesh3d(props.pulse_mesh.clone().unwrap_or_default()),
                MeshMaterial3d(mh.clone()),
                crate::headset::Overlay("player colour ring at the feet"),
                Transform::default(),
                Visibility::Hidden,
                bevy::light::NotShadowCaster,
            ))
            .id();
        props.feet.push((e, mh));
    }
    for p in 0..m.pl.len().min(props.feet.len()) {
        let fe = props.feet[p].0;
        let c = feet.iter().find(|f| f.0 == p).map(|f| f.1);
        let on = c.is_some() && shown && !m.pl[p].benched;
        if let Ok((mut tf, mut v)) = vis.get_mut(fe) {
            *v = if on { Visibility::Inherited } else { Visibility::Hidden };
            tf.translation = gd(m.pl[p].pos) + Vec3::new(0.0, 0.05, 0.0);
        }
        if let (true, Some(c)) = (on, c) {
            if let (Ok(mut mh), Some((_, h))) = (mesh_of.get_mut(fe), props.feet_meshes.iter().find(|x| x.0 == c)) {
                if mh.0 != *h {
                    mh.0 = h.clone();
                }
            }
        }
    }
    let now = m.clock as f32;
    let log = std::env::var("VU_UI_LOG").is_ok();
    for &(p, c) in &feet {
        let moved = props.pulses.iter().position(|x| x.0 == c).filter(|&i| props.pulses[i].1 != p);
        if log && (moved.is_some() || !props.pulses.iter().any(|x| x.0 == c)) {
            eprintln!("[ring] control ring {:?} ({:?}) on player {} #{} team {} (clock {:.2})", c, cr::pattern_of(c), p, m.pl[p].number, m.pl[p].team, m.clock);
        }
        match props.pulses.iter().position(|x| x.0 == c) {
            Some(i) if props.pulses[i].1 == p => {}
            Some(i) => {
                props.pulses[i].1 = p;
                props.pulses[i].4 = now;
            }
            None => {
                let mh = mats.add(blend(Color::WHITE));
                let e = commands
                    .spawn((
                        Mesh3d(props.pulse_mesh.clone().unwrap_or_default()),
                        MeshMaterial3d(mh.clone()),
                        crate::headset::Overlay("player colour ring at the feet"),
                        Transform::default(),
                        Visibility::Hidden,
                        bevy::light::NotShadowCaster,
                    ))
                    .id();
                props.pulses.push((c, p, e, mh, now));
            }
        }
    }
    let halos = std::env::var("VU_SHOT").is_err() || std::env::var("VU_SHOT_PULSE").is_ok();
    for (c, p, e, mh, t0) in props.pulses.iter() {
        let live = halos && feet.iter().any(|f| f == &(*p, *c)) && shown && *p < m.pl.len();
        let at = if live { cr::pulse_at(now - t0) } else { None };
        if let Ok((mut tf, mut v)) = vis.get_mut(*e) {
            *v = if at.is_some() { Visibility::Inherited } else { Visibility::Hidden };
            if let Some((s, _)) = at {
                tf.translation = gd(m.pl[*p].pos) + Vec3::new(0.0, 0.055, 0.0);
                tf.scale = Vec3::new(s, 1.0, s);
            }
        }
        if let (Some((_, a)), Some(mut mm)) = (at, mats.get_mut(mh)) {
            mm.base_color = Color::srgba_u8(c.0, c.1, c.2, (a * 255.0) as u8);
        }
    }
    while props.rings.len() < m.pl.len() {
        let mh = mats.add(blend(Color::WHITE));
        let e = commands
            .spawn((
                Mesh3d(meshes.add(Torus::new(0.62, 0.78))),
                MeshMaterial3d(mh.clone()),
                crate::headset::Overlay("ring under each player"),
                Transform::from_scale(Vec3::new(1.0, 0.15, 1.0)),
                Visibility::Hidden,
                bevy::light::NotShadowCaster,
            ))
            .id();
        props.rings.push((e, mh));
        let mesh = meshes.add(arrow_mesh(Vec3::ZERO, Vec3::ZERO));
        let a = commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mats.add(blend(ARROW_COLOUR))),
                crate::headset::Overlay("open-cut arrows"),
                Transform::default(),
                Visibility::Hidden,
                NoFrustumCulling,
                bevy::light::NotShadowCaster,
            ))
            .id();
        props.arrows.push((a, mesh));
    }
    for t in 0..2usize {
        let team = m.teams[t].clone();
        for p in team {
            let (re, mh) = props.rings[p].clone();
            let (ae, am) = props.arrows[p].clone();
            if m.pl[p].benched {
                for x in [re, ae] {
                    if let Ok((_, mut v)) = vis.get_mut(x) {
                        *v = Visibility::Hidden;
                    }
                }
                continue;
            }
            let pos = gd(m.pl[p].pos);
            let shown = m.is_human(t as i64) && m.offence == t as i64 && m.phase == Phase::HOLD && !replaying;
            let dest = if !shown {
                Var::Nil
            } else if crate::netplay::not_joiner() {
                m.open_cut_dest(Some(p))
            } else {
                crate::netplay::joiner_arrow(p).map_or(Var::Nil, |(x, z)| Var::V3(vu_gd::Vec3::new(x as f64, 0.0, z as f64)))
            };
            let show_a = matches!(dest, Var::V3(_)) && !intro;
            if let Ok((_, mut v)) = vis.get_mut(ae) {
                *v = if show_a { Visibility::Inherited } else { Visibility::Hidden };
            }
            if let (true, Var::V3(d)) = (show_a, &dest) {
                meshes.insert(&am, arrow_mesh(pos, gd(*d))).ok();
            }
            let col = if Some(p) == m.holder {
                let s = (m.stall / 10.0).clamp(0.0, 1.0) as f32;
                Some(Color::srgb(1.0, 0.9 - 0.7 * s, 0.2 - 0.05 * s))
            } else if Some(p) == m.receiver {
                Some(Color::srgb(0.3, 1.0, 0.9))
            } else if (Some(p) == m.human || m.is_seat_(Some(p))) && !feet.iter().any(|f| f.0 == p) {
                Some(Color::WHITE)
            } else {
                None
            };
            let on = col.is_some() && !intro;
            if let Ok((mut tf, mut v)) = vis.get_mut(re) {
                *v = if on { Visibility::Inherited } else { Visibility::Hidden };
                tf.translation = pos + Vec3::new(0.0, 0.04, 0.0);
            }
            if let (true, Some(c), Some(mut mm)) = (on, col, mats.get_mut(&mh)) {
                mm.base_color = c;
            }
        }
    }
}

fn update_catch_ring(
    sim: NonSendMut<Sim>,
    ui: Option<NonSend<crate::ui::Ui>>,
    mut ring: Query<(&mut CatchRing, &mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let m = &mut sim.into_inner().m;
    let Ok((mut cr, mut t, mut v, mut mat)) = ring.single_mut() else { return };
    let replaying = ui.as_deref().is_some_and(|u| u.replay.playing);
    let br = &m.bk_ring;
    let by = if br.is_empty() { None } else { br.at("by").p() };
    let on = m.practice == "breakaway"
        && !replaying
        && by.is_some()
        && (m.clock - br.at("t").f() < k::BK_RING_SHOW || m.phase == Phase::GOAL);
    let clear = on && br.at("clear").b();
    *v = if on { Visibility::Inherited } else { Visibility::Hidden };
    if let (true, Some(p)) = (on, by) {
        let cp = gd(m.pl[p].pos);
        t.translation = Vec3::new(cp.x, 0.06, cp.z);
        mat.0 = cr.mats[if clear { 0 } else { 1 }].clone();
    }
    let now = if on { Some(clear) } else { None };
    if now != cr.shown {
        cr.shown = now;
        if std::env::var("VU_UI_LOG").is_ok() {
            match (now, by) {
                (Some(c), Some(p)) => eprintln!("[ring] breakaway catch ring on #{}: {} (nearest chaser {} {} m)", m.pl[p].number, if c { "green" } else { "red" }, if c { "beyond" } else { "within" }, k::BK_CLEAR),
                _ => eprintln!("[ring] breakaway catch ring off"),
            }
        }
    }
}

pub const RING_MARGIN: f64 = 0.2;

pub fn ring_clear(was_red: bool, near: f64) -> bool {
    if was_red { near > k::BK_CLEAR + RING_MARGIN } else { near >= k::BK_CLEAR }
}

fn update_live_rings(
    sim: NonSendMut<Sim>,
    ui: Option<NonSend<crate::ui::Ui>>,
    catch: Query<&CatchRing>,
    mut rings: Query<(&mut LiveRing, &mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>), Without<CatchRing>>,
) {
    let m = &mut sim.into_inner().m;
    let Ok(cr) = catch.single() else { return };
    let replaying = ui.as_deref().is_some_and(|u| u.replay.playing);
    let o = m.offence;
    let mut who: Vec<(usize, bool, f64)> = vec![];
    if m.practice == "breakaway" && !replaying && (0..2).contains(&o) {
        let thrower = if m.holder.is_none() { m.thrower } else { None };
        for &p in &m.teams[o as usize] {
            if m.pl[p].benched || Some(p) == m.holder || Some(p) == thrower {
                continue;
            }
            let near = m.teams[1 - o as usize].iter().filter(|&&q| !m.pl[q].benched).map(|&q| m.pl[q].pos.distance_to(m.pl[p].pos)).fold(1e9, f64::min);
            who.push((p, true, near));
        }
    }
    let log = std::env::var("VU_UI_LOG").is_ok();
    for (i, (mut lr, mut t, mut v, mut mat)) in rings.iter_mut().enumerate() {
        let now = who.get(i).copied().map(|(p, _, near)| (p, ring_clear(lr.on == Some((p, false)), near), near));
        *v = if now.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if let Some((p, clear, near)) = now {
            let cp = gd(m.pl[p].pos);
            t.translation = Vec3::new(cp.x, 0.06, cp.z);
            mat.0 = cr.mats[if clear { 0 } else { 1 }].clone();
            if log && lr.on.map(|(q, c)| (q, c)) != Some((p, clear)) {
                eprintln!("[ring] live #{}: {} (nearest defender {:.3} m, clock {:.2})", m.pl[p].number, if clear { "green" } else { "red" }, near, m.clock);
            }
        }
        lr.on = now.map(|(p, c, _)| (p, c));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_ring_turns_red_at_once_and_green_past_the_margin() {
        let near = [2.5, 2.05, 1.98, 2.05, 2.15, 2.2, 2.21, 2.1, 2.0, 1.99, 2.3];
        let mut red = false;
        let mut got = vec![];
        for d in near {
            red = !ring_clear(red, d);
            got.push(if red { 'R' } else { 'G' });
        }
        assert_eq!(got.into_iter().collect::<String>(), "GGRRRRGGGRG");
        assert!(!ring_clear(false, 1.999) && !ring_clear(true, 1.999));
    }
}
