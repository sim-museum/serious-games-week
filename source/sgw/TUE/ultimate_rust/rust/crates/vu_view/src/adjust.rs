// SPDX-License-Identifier: MPL-2.0

use crate::bodies::{AthletePose, Body};
pub use crate::grip::GripKind;
use crate::hand_reach::ReachIn;
use crate::sim::{gd, DiscMesh, Sim};
use crate::skel::{BoneRig, Sk};
use bevy::prelude::*;
use vu_sim::match_::Phase;

#[derive(Clone, Default)]
pub struct AdjustIn {
    pub reach: ReachIn,
    pub grip: GripKind,
    pub look_target: Vec3,
    pub looking: bool,
    pub nerves: f32,
    pub slump: f32,
    pub drop: f32,
    pub facing: Vec3,
    pub body_k: f32,
    pub owf: bool,
    pub throw_clock: f32,
    pub left_throwing: bool,
    pub catch_w: f32,
    pub stance: crate::mark_stance::StanceIn,
}

pub fn off(part: &str) -> bool {
    static OFF: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    OFF.get_or_init(|| std::env::var("VU_BONES_OFF").unwrap_or_default()).split(',').any(|p| p == part)
}

fn log_id() -> Option<usize> {
    static ID: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *ID.get_or_init(|| std::env::var("VU_BONE_LOG").ok().and_then(|v| v.parse().ok()))
}

pub struct AdjustPlugin;

impl Plugin for AdjustPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, adjust_bones.in_set(crate::bodies::BoneAdjust));
    }
}

pub struct HeldDiscPlugin;

impl Plugin for HeldDiscPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, place_held_disc.after(crate::bodies::BoneAdjust).before(TransformSystems::Propagate));
        app.add_systems(PostUpdate, scale_disc.after(place_held_disc).before(TransformSystems::Propagate));
    }
}

#[allow(clippy::too_many_arguments)]
fn adjust_bones(
    time: Res<Time>,
    real: Res<Time<Real>>,
    vtime: Res<Time<Virtual>>,
    mut rigs: Query<(&AthletePose, &mut BoneRig, Option<&Body>)>,
    mut tf: Query<&mut Transform>,
    parents: Query<&ChildOf>,
) {
    let dt = if vtime.is_paused() { real.delta_secs() } else { time.delta_secs() }.min(0.1);
    for (pose, mut rig, body) in &mut rigs {
        if !pose.visible {
            continue;
        }
        let Some(mut sk) = Sk::read(&rig, &tf, &parents) else { continue };
        let a = &pose.adj;
        let facing = Vec3::new(pose.yaw.sin(), 0.0, pose.yaw.cos());
        let facing = if a.facing != Vec3::ZERO { a.facing } else { facing };
        if !off("comp") {
            crate::composure::apply(&mut rig, &mut sk, a.nerves, a.slump, dt);
        }
        if !off("stance") {
            crate::mark_stance::apply(&mut rig, &mut sk, &a.stance, facing);
        }
        crate::foot_lock::apply(&mut rig, &mut sk, if off("drop") { 0.0 } else { a.drop }, facing, dt, !off("lock"));
        if !off("head") {
            crate::head_look::apply(&mut rig, &mut sk, a.look_target, a.looking, facing, dt);
        }
        if !off("reach") {
            crate::hand_reach::apply(&mut rig, &mut sk, &a.reach, facing, !off("replant"));
        }
        if !off("grip") {
            crate::grip::apply(&mut rig, &mut sk, a.grip, dt);
        }
        rig.hands = [sk.world(rig.ix.arms[0][2]), sk.world(rig.ix.arms[1][2])];
        rig.disc_held = crate::grip::held_disc(&rig, &sk, a, facing);
        rig.feet = [sk.world(rig.ix.legs[0][2]), sk.world(rig.ix.legs[1][2])];
        rig.head_pos = sk.world(rig.ix.head);
        for i in 0..2 {
            let a = rig.ix.arms[i];
            let (s, e, w) = (sk.world(a[0]), sk.world(a[1]), sk.world(a[2]));
            let fwd = (w - e).normalize_or_zero();
            rig.arm_joints[i] = [s, e, w, w + fwd * crate::fp_arms::HAND_LEN];
        }
        rig.catch_w = a.catch_w;
        rig.toes_w = [sk.world(rig.ix.toes[0]), sk.world(rig.ix.toes[1])];
        rig.placed = true;
        sk.write(&rig, &mut tf);
        if let (Some(id), Some(b)) = (log_id(), body) {
            if b.0 == id {
                eprintln!(
                    "bone {id} reach_w {:.3} miss {:.3} hand {:.3} {:.3} {:.3} held {:.3} {:.3} {:.3} foot_l {:.4} {:.4} {:.4} foot_r {:.4} {:.4} {:.4} lock {} {} w {:.2} {:.2} drop {:.3} head_w {:.2}",
                    rig.reach_w, rig.last_miss.length(), rig.hands[0].x, rig.hands[0].y, rig.hands[0].z,
                    rig.disc_held.x, rig.disc_held.y, rig.disc_held.z, rig.feet[0].x, rig.feet[0].y, rig.feet[0].z, rig.feet[1].x, rig.feet[1].y, rig.feet[1].z,
                    rig.locked[0] as i32, rig.locked[1] as i32, rig.foot_w[0], rig.foot_w[1], a.drop, rig.head_w
                );
            }
        }
    }
}

fn place_held_disc(
    sim: NonSend<Sim>,
    rigs: Query<(&Body, &AthletePose, &BoneRig)>,
    mut disc: Query<&mut Transform, With<DiscMesh>>,
) {
    let Ok(mut t) = disc.single_mut() else { return };
    let m = &sim.m;
    let follow = match m.holder {
        Some(h) if matches!(m.phase, Phase::HOLD | Phase::PICKUP | Phase::GOAL) => Some(h),
        _ if m.phase == Phase::LINE_UP => Some(m.pulling_team() as usize * vu_sim::match_::PLAYERS as usize + 3),
        _ if m.phase == Phase::DEAD && !m.dead.is_empty() => m.dead.get("take", vu_sim::var::Var::Nil).p(),
        _ => None,
    };
    let Some(id) = follow else { return };
    let Some((_, pose, rig)) = rigs.iter().find(|(b, _, _)| b.0 == id) else { return };
    if !rig.placed {
        return;
    }
    let a = &pose.adj;
    t.translation = if a.left_throwing { rig.hands[1] } else { rig.disc_held };
    let mut n = Vec3::Y;
    if m.phase == Phase::HOLD {
        if let Some(pend) = &m.pending {
            if let Some(st) = &pend.borrow().state {
                let sn = gd(st.borrow().normal);
                if sn.length_squared() > 1e-6 {
                    let hw = a.reach.weight().max(a.reach.snap());
                    n = Quat::IDENTITY.slerp(Quat::from_rotation_arc(Vec3::Y, sn.normalize()), hw) * Vec3::Y;
                }
            }
        }
    }
    t.rotation = Quat::from_rotation_arc(Vec3::Y, n.normalize());
}

fn scale_disc(cam: Query<&GlobalTransform, With<crate::MainCam>>, mut disc: Query<&mut Transform, With<DiscMesh>>) {
    let (Ok(c), Ok(mut t)) = (cam.single(), disc.single_mut()) else { return };
    let d = c.translation().distance(t.translation);
    let (e0, e1) = (crate::sim::DISC_NEAR[0], crate::sim::DISC_NEAR[1]);
    let x = ((d - e0) / (e1 - e0)).clamp(0.0, 1.0);
    let k = 1.0 + (crate::sim::DISC_FAR - 1.0) * x * x * (3.0 - 2.0 * x);
    t.scale = Vec3::splat(k);
}
