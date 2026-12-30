// SPDX-License-Identifier: MPL-2.0

use crate::skel::{two_bone_ik, BoneRig, Sk};
use bevy::prelude::*;

pub const STANCE_SPREAD: f32 = 0.15;
pub const HUNCH_DEG: f32 = 14.0;
pub const ARM_REACH: f32 = 0.86;
pub const ARM_OUT: [f32; 3] = [0.80, 0.45, 0.22];
pub const ARM_OUT_LOW: [f32; 3] = [0.72, 0.42, 0.55];
pub const ARM_HIGH: [f32; 3] = [0.65, 0.35, -0.65];
pub const TENSION_BOB: f32 = 0.012;
pub const TENSION_HZ: f32 = 1.7;
pub const TENSION_SWAY: f32 = 0.025;
pub const THRUST_REACH: f32 = 0.75;

#[derive(Clone, Copy, Debug, Default)]
pub struct StanceIn {
    pub w: f32,
    pub t: f32,
    pub right_high: bool,
    pub high: bool,
    pub thrust: f32,
    pub thrust_at: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Targets {
    pub hands: [Vec3; 2],
    pub elbow_poles: [Vec3; 2],
    pub feet_shift: [Vec3; 2],
}

pub fn stance_targets(s: &StanceIn, shoulders: [Vec3; 2], arm_len: [f32; 2], facing: Vec3) -> Targets {
    let fwd = Vec3::new(facing.x, 0.0, facing.z).normalize_or(Vec3::Z);
    let right = fwd.cross(Vec3::Y);
    let phase = s.t * TENSION_HZ * std::f32::consts::TAU;
    let mut hands = [Vec3::ZERO; 2];
    let mut poles = [Vec3::ZERO; 2];
    for i in 0..2 {
        let side = if i == 0 { right } else { -right };
        let high = (i == 0) == s.right_high;
        let d = if s.high { ARM_HIGH } else if high { ARM_OUT } else { ARM_OUT_LOW };
        let dir = (side * d[0] + fwd * d[1] - Vec3::Y * d[2]).normalize();
        let sway = Vec3::Y * (TENSION_SWAY * (phase + i as f32 * 1.9).sin());
        let mut h = shoulders[i] + dir * arm_len[i] * ARM_REACH + sway;
        if s.thrust > 0.0 {
            let other = shoulders[1 - i];
            if shoulders[i].distance(s.thrust_at) <= other.distance(s.thrust_at) {
                let to = s.thrust_at - shoulders[i];
                let reach = arm_len[i] * 0.97;
                let at = shoulders[i] + to.normalize_or_zero() * to.length().min(reach);
                h = h.lerp(at, (THRUST_REACH * s.thrust).clamp(0.0, 1.0));
            }
        }
        hands[i] = h;
        poles[i] = shoulders[i] + side * 0.35 - Vec3::Y * 0.5 - fwd * 0.3;
    }
    let feet_shift = [-right * STANCE_SPREAD * s.w, right * STANCE_SPREAD * s.w];
    Targets { hands, elbow_poles: poles, feet_shift }
}

pub fn bob(s: &StanceIn) -> f32 {
    TENSION_BOB * s.w * (0.5 - 0.5 * (s.t * TENSION_HZ * std::f32::consts::TAU).cos())
}

pub fn apply(rig: &mut BoneRig, sk: &mut Sk, s: &StanceIn, facing: Vec3) {
    let w = s.w.clamp(0.0, 1.0);
    if w <= 1e-3 {
        return;
    }
    let ix = rig.ix;
    sk.rotate(ix.spine1, Quat::from_axis_angle(Vec3::X, (HUNCH_DEG * w).to_radians()));
    let k = sk.xf.x_axis.truncate().length();
    let shoulders = [sk.world(ix.arms[0][0]), sk.world(ix.arms[1][0])];
    let t = stance_targets(s, shoulders, [rig.arm_len[0] * k, rig.arm_len[1] * k], facing);
    for i in 0..2 {
        let [a, f, h] = ix.arms[i];
        two_bone_ik(sk, a, f, h, sk.to_skel(t.hands[i]), sk.to_skel(t.elbow_poles[i]), w);
    }
    let fwd = Vec3::new(facing.x, 0.0, facing.z).normalize_or(Vec3::Z);
    for i in 0..2 {
        let [up, low, ft] = ix.legs[i];
        let foot = sk.world(ft) + t.feet_shift[i];
        let pole = sk.world(low) + fwd * 0.6 + t.feet_shift[i] * 1.5 + Vec3::new(0.0, 0.1, 0.0);
        two_bone_ik(sk, up, low, ft, sk.to_skel(foot), sk.to_skel(pole), 1.0);
    }
}

