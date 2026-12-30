// SPDX-License-Identifier: MPL-2.0

use crate::athlete::{AthleteState, ClipDb};
use crate::cues::{self, Drawn};
use bevy::prelude::*;
use vu_sim::match_::{Match, DT};

pub struct SimPlugin {
    pub seed: i64,
}

pub struct Sim {
    pub m: Match,
    pub prev: Vec<Vec3>,
    pub ticks: u64,
    pub bodies: Vec<AthleteState>,
    pub drawn: Drawn,
    pub db: std::sync::Arc<ClipDb>,
    pub athlete_ns: u64,
}

impl Sim {
    pub fn snapshot(&self) -> Vec<Vec3> {
        let mut v: Vec<Vec3> = self.m.pl.iter().map(|p| gd(p.pos)).collect();
        v.push(gd(self.m.disc.pos));
        v
    }
    pub fn mirror_tick(&mut self) {
        self.prev = self.snapshot();
        self.ticks += 1;
        let db = self.db.clone();
        cues::advance(&mut self.m, &mut self.bodies, &mut self.drawn, &db, DT as f32);
    }
    pub fn reseed(&mut self, seed: i64) {
    let hs = std::env::var("VU_HUMAN").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| {
        let h = crate::args::config().human_side();
        if h < 0 && std::env::var("VU_HUD_FORCE").is_ok() { 0 } else { h }
    });
    let mut m = Match::new(seed, hs);
        m.async_ai = false;
        crate::input::setup_match(&mut m);
        self.bodies = cues::make_bodies(&m, &self.db);
        self.m = m;
        self.drawn = Drawn::default();
        self.prev = self.snapshot();
    }
    pub fn swap_match(&mut self, m: Match) -> Match {
        let old = std::mem::replace(&mut self.m, m);
        self.bodies = cues::make_bodies(&self.m, &self.db);
        self.drawn = Drawn::default();
        self.pose_only();
        old
    }
    pub fn pose_only(&mut self) {
        self.prev = self.snapshot();
        let db = self.db.clone();
        cues::advance(&mut self.m, &mut self.bodies, &mut self.drawn, &db, DT as f32);
    }

    pub fn tick(&mut self) {
        self.prev = self.snapshot();
        self.m.step(DT);
        self.ticks += 1;
        let db = self.db.clone();
        let t0 = std::time::Instant::now();
        cues::advance(&mut self.m, &mut self.bodies, &mut self.drawn, &db, DT as f32);
        self.athlete_ns += t0.elapsed().as_nanos() as u64;
    }
}

pub fn gd(v: vu_gd::Vec3) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

#[derive(Component)]
pub struct DiscMesh;

pub fn build_sim(seed: i64) -> Sim {
    let hs = std::env::var("VU_HUMAN").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| {
        let h = crate::args::config().human_side();
        if h < 0 && std::env::var("VU_HUD_FORCE").is_ok() { 0 } else { h }
    });
    let mut m = Match::new(seed, hs);
    m.async_ai = false;
    crate::input::setup_match(&mut m);
    let db = std::sync::Arc::new(ClipDb::load(&crate::athlete::assets_dir().join("players/clips.json")));
    let bodies = cues::make_bodies(&m, &db);
    let mut s = Sim { m, prev: vec![], ticks: 0, bodies, drawn: Drawn::default(), db, athlete_ns: 0 };
    s.prev = s.snapshot();
    s
}

impl Plugin for SimPlugin {
    fn build(&self, app: &mut App) {
        let s = build_sim(self.seed);
        let db = s.db.clone();
        app.insert_resource(crate::bodies::Db(db)).insert_non_send(s)
            .add_systems(Startup, spawn_bodies)
            .add_systems(FixedUpdate, step_sim.run_if(crate::input::not_held).run_if(crate::netplay::not_joiner))
            .add_systems(FixedUpdate, pose_in_pick.run_if(crate::netplay::not_joiner))
            .add_systems(Update, place_disc);
    }
}

fn pose_in_pick(mut sim: NonSendMut<Sim>, h: Option<Res<crate::input::Human>>) {
    if h.is_some_and(|h| h.pick.on && h.hold) {
        sim.pose_only();
    }
}

pub fn step_sim(mut sim: NonSendMut<Sim>) {
    sim.tick();
}

fn spawn_bodies(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(disc_mesh())),
        MeshMaterial3d(mats.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.98, 0.95),
            perceptual_roughness: 0.45,
            cull_mode: None,
            double_sided: true,
            ..default()
        })),
        Transform::default(),
        DiscMesh,
    ));
}

const DISC_PROFILE: [[f32; 2]; 22] = [[0.0, 0.0050], [0.04, 0.0048], [0.08, 0.0040], [0.105, 0.0028], [0.120, 0.0012],
    [0.128, -0.0008], [0.1330, -0.0035], [0.1360, -0.0075], [0.1370, -0.0120], [0.1365, -0.0175],
    [0.1350, -0.0225], [0.1325, -0.0258], [0.1290, -0.0272], [0.1255, -0.0262], [0.1235, -0.0230],
    [0.1228, -0.0160], [0.1222, -0.0090], [0.1200, -0.0040], [0.1150, -0.0010], [0.0900, 0.0012],
    [0.0500, 0.0024], [0.0, 0.0028]];
const DISC_SEGMENTS: usize = 72;
pub const DISC_FAR: f32 = 1.6;
pub const DISC_NEAR: [f32; 2] = [6.0, 25.0];

pub fn disc_mesh() -> Mesh {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    let prof = &DISC_PROFILE;
    let nrm: Vec<Vec2> = (0..prof.len())
        .map(|j| {
            let a = prof[j.saturating_sub(1)];
            let b = prof[(j + 1).min(prof.len() - 1)];
            let t = Vec2::new(b[0] - a[0], b[1] - a[1]).normalize();
            Vec2::new(-t.y, t.x)
        })
        .collect();
    let (mut pos, mut nor) = (Vec::new(), Vec::new());
    for i in 0..DISC_SEGMENTS {
        let a0 = std::f32::consts::TAU * i as f32 / DISC_SEGMENTS as f32;
        let a1 = std::f32::consts::TAU * (i + 1) as f32 / DISC_SEGMENTS as f32;
        for j in 0..prof.len() - 1 {
            for (ang, k) in [(a0, j), (a1, j), (a1, j + 1), (a0, j), (a1, j + 1), (a0, j + 1)] {
                let (c, sn) = (ang.cos(), ang.sin());
                let (pr, nn) = (prof[k], nrm[k]);
                nor.push(Vec3::new(nn.x * c, nn.y, nn.x * sn).normalize().to_array());
                pos.push([pr[0] * c, pr[1], pr[0] * sn]);
            }
        }
    }
    let n = pos.len() as u32;
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_indices(Indices::U32((0..n).collect()))
}

pub fn place_disc(sim: NonSend<Sim>, time: Res<Time<Fixed>>, mut disc: Query<&mut Transform, With<DiscMesh>>) {
    let a = time.overstep_fraction();
    let now = sim.snapshot();
    if let Ok(mut t) = disc.single_mut() {
        let n = now.len() - 1;
        t.translation = sim.prev[n].lerp(now[n], a);
        let up = gd(sim.m.disc.normal);
        if up.length_squared() > 1e-6 {
            t.rotation = Quat::from_rotation_arc(Vec3::Y, up.normalize());
        }
    }
}
