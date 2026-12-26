// SPDX-License-Identifier: MPL-2.0

use crate::input::Human;
use crate::sim::Sim;
use crate::geom::{mat, unlit, Builder};
use bevy::input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest};
use bevy::prelude::*;
use std::time::Duration;
use vu_sim::field::{GOAL_LINE, HALF_L, HALF_W, WIDTH};
use vu_sim::match_::consts::{self as k, Phase};

pub const COUNT_IN: f32 = 0.86;
pub const COUNT_OUT: f32 = 1.08;

pub struct FieldMarksPlugin;

impl Plugin for FieldMarksPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build_count_ring).add_systems(Update, (update_count_ring, update_chalk, breath_rumble));
    }
}

#[derive(Component)]
struct CountRing {
    drawn: i64,
}

#[derive(Component)]
struct Chalk;

fn build_count_ring(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let m = StandardMaterial { alpha_mode: AlphaMode::Blend, cull_mode: None, ..unlit(Color::WHITE) };
    commands.spawn((
        Mesh3d(meshes.add(Builder::default().build())),
        MeshMaterial3d(mats.add(m)),
        Transform::default(),
        Visibility::Hidden,
        bevy::light::NotShadowCaster,
        CountRing { drawn: -1 },
        crate::headset::Overlay("stall-count ring"),
    ));
}

pub fn count_ring_mesh(n: i64, d: f32) -> Mesh {
    let mut b = Builder::default();
    let seg = std::f32::consts::TAU / 10.0;
    for i in 0..10i64 {
        let mut col = Color::srgba(1.0, 1.0, 1.0, 0.28);
        if i < n {
            col = if i >= 5 { Color::srgba(1.0, 0.22, 0.18, 0.95) } else { Color::srgba(1.0, 0.85, 0.25, 0.95) };
        }
        let a0 = i as f32 * seg + 0.05;
        let a1 = (i + 1) as f32 * seg - 0.05;
        for j in 0..5 {
            let b0 = a0 + (a1 - a0) * (j as f32 / 5.0);
            let b1 = a0 + (a1 - a0) * ((j + 1) as f32 / 5.0);
            let p = [Vec3::new(b0.cos() * d, 0.0, b0.sin()), Vec3::new(b1.cos() * d, 0.0, b1.sin())];
            let q = [p[0] * COUNT_IN, p[0] * COUNT_OUT, p[1] * COUNT_IN, p[1] * COUNT_OUT];
            for v in [[q[0], q[1], q[3]], [q[0], q[3], q[2]]] {
                b.tri(v, [col; 3], Some(Vec3::Y));
            }
        }
    }
    b.build()
}

fn update_count_ring(
    sim: NonSend<Sim>,
    ui: Option<NonSend<crate::ui::Ui>>,
    mut q: Query<(&mut CountRing, &mut Transform, &mut Visibility, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Ok((mut ring, mut tf, mut vis, mesh)) = q.single_mut() else { return };
    let m = &sim.m;
    let playing = ui.as_deref().is_some_and(|u| u.replay.playing);
    let intro = ui.as_deref().is_some_and(|u| u.intro.is_some());
    let on = m.practice.is_empty() && !m.ttb && m.phase == Phase::HOLD && m.holder.is_some() && !intro && !playing;
    *vis = if on { Visibility::Inherited } else { Visibility::Hidden };
    if !on {
        ring.drawn = -1;
        return;
    }
    let h = &m.pl[m.holder.unwrap()];
    tf.translation = Vec3::new(h.pos.x, 0.05, h.pos.z);
    let n = m.stall as i64;
    let d = m.dir[m.offence as usize];
    let key = n * 2 + if d > 0 { 1 } else { 0 };
    if key == ring.drawn {
        return;
    }
    ring.drawn = key;
    meshes.insert(&mesh.0, count_ring_mesh(n, d as f32)).ok();
}

fn update_chalk(
    sim: NonSend<Sim>,
    human: Option<Res<Human>>,
    ui: Option<NonSend<crate::ui::Ui>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut q: Query<(&mut Transform, &mut Visibility), With<Chalk>>,
) {
    let m = &sim.m;
    let goal_chalk = human.as_deref().is_some_and(|h| h.s.goal_chalk);
    let intro = ui.as_deref().is_some_and(|u| u.intro.is_some());
    let show = goal_chalk && m.pickup && m.practice.is_empty() && m.is_human(1 - m.offence) && !m.is_human(m.offence) && !intro;
    if std::env::var("VU_CHALK_LOG").is_ok() && sim.ticks % 120 == 0 {
        eprintln!("[chalk] tick={} show={show} goal_chalk={goal_chalk} pickup={} human={} offence={} drawn={}", sim.ticks, m.pickup, m.human_team, m.offence, q.iter().count());
    }
    let Ok((mut tf, mut vis)) = q.single_mut() else {
        if show {
            let (w, ez) = (0.12f32, (HALF_L - GOAL_LINE) as f32);
            let (hw, wd) = (HALF_W as f32, WIDTH as f32);
            let c = mats.add(mat(Color::srgb(0.86, 0.86, 0.82), 1.0));
            let mut kids = Vec::new();
            for z in [-hw, hw] {
                kids.push((Cuboid::new(ez + w, 0.012, w), Vec3::new(0.0, 0.008, z)));
            }
            for x in [-ez * 0.5, ez * 0.5] {
                kids.push((Cuboid::new(w, 0.012, wd + w), Vec3::new(x, 0.008, 0.0)));
            }
            commands
                .spawn((Chalk, crate::headset::Overlay("pickup end-zone chalk"), Transform::default(), Visibility::Inherited))
                .with_children(|p| {
                    for (c3, at) in kids {
                        p.spawn((Mesh3d(meshes.add(c3)), MeshMaterial3d(c.clone()), Transform::from_translation(at)));
                    }
                });
        }
        return;
    };
    if !show {
        *vis = Visibility::Hidden;
        return;
    }
    *vis = Visibility::Inherited;
    let d = m.dir[m.offence as usize] as f32;
    tf.translation = Vec3::new(d * (GOAL_LINE + HALF_L) as f32 * 0.5, 0.0, 0.0);
}

fn breath_rumble(
    sim: NonSend<Sim>,
    human: Option<Res<Human>>,
    mut rumbled: Local<i64>,
    mut out: MessageWriter<GamepadRumbleRequest>,
) {
    let Some(h) = human else { return };
    let m = &sim.m;
    let dev = h.pad_device();
    let dev2 = if m.two_players() { h.seat_device(m, 1) } else { -1 };
    let held = (h.pad.x_down && dev >= 0) || (h.pad2.x_down && dev2 >= 0);
    if !m.huddle_open || !held {
        *rumbled = -1;
        return;
    }
    let kk = (m.breath_time / k::BREATH) as i64;
    if kk != *rumbled && kk < k::BREATHS {
        *rumbled = kk;
        for (down, d) in [(h.pad.x_down, dev), (h.pad2.x_down, dev2)] {
            if down && d >= 0 {
                if let Some(e) = h.devices.iter().find(|x| x.id == d).and_then(|x| x.entity) {
                    out.write(GamepadRumbleRequest::Add {
                        duration: Duration::from_secs_f64(k::BREATH_IN),
                        intensity: GamepadRumbleIntensity { strong_motor: 0.0, weak_motor: 0.25 },
                        gamepad: e,
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn colours(m: &Mesh) -> Vec<[f32; 4]> {
        match m.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(VertexAttributeValues::Float32x4(v)) => v.clone(),
            _ => panic!("no colours"),
        }
    }

    #[test]
    fn ring_has_ten_arcs_of_five_quads_coloured_by_count() {
        let m = count_ring_mesh(7, 1.0);
        let c = colours(&m);
        assert_eq!(c.len(), 10 * 5 * 6, "10 arcs x 5 quads x 6 vertices");
        let arc = |i: usize| c[i * 30];
        assert!(arc(0)[0] > 0.9 && arc(0)[2] < 0.2 && arc(4)[3] > 0.9, "1-5 yellow");
        assert!(arc(5)[1] < 0.1 && arc(6)[3] > 0.9, "6-7 red");
        assert!(arc(7)[3] < 0.3, "8 faint");
        assert!(colours(&count_ring_mesh(0, -1.0)).iter().all(|c| c[3] < 0.3), "no count: all faint");
    }
}
