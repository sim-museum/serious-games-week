// SPDX-License-Identifier: MPL-2.0

use crate::skel::{smoothstep, BoneRig, Sk};
use bevy::prelude::*;

const CURL: f32 = 85.0 * std::f32::consts::PI / 180.0;
const STRAIGHT: f32 = -15.0 * std::f32::consts::PI / 180.0;
const EASE: f32 = 0.15;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GripKind {
    #[default]
    None,
    Fist,
    Fingers,
}

pub fn apply(rig: &mut BoneRig, sk: &mut Sk, grip: GripKind, dt: f32) {
    if grip != GripKind::None {
        rig.grip_last = grip;
    }
    let goal = if grip != GripKind::None { 1.0 } else { 0.0 };
    let step = dt / EASE;
    rig.grip_w += (goal - rig.grip_w).clamp(-step, step);
    if rig.grip_w <= 0.001 {
        return;
    }
    let a = (if rig.grip_last == GripKind::Fist { CURL } else { STRAIGHT }) * rig.grip_w;
    let f = rig.ix.finger;
    let q = sk.local_rot(f);
    sk.set_local_rot(f, q * Quat::from_axis_angle(Vec3::X, a));
}

pub const GRIP_DIST: f32 = 0.08;
pub const DISC_R: f32 = 0.13;
pub const OWF_GRIP: f32 = 0.09;
pub const OWF_UNDER: f32 = 0.035;
pub const OWF_TAKE: f32 = 0.3;
pub const UNHURRIED_REL: f32 = 0.6;

pub fn held_disc(rig: &BoneRig, sk: &Sk, a: &crate::adjust::AdjustIn, facing: Vec3) -> Vec3 {
    let hand = rig.ix.arms[0][2];
    let hands_final = sk.world(hand);
    let y = sk.xf.transform_vector3(sk.basis(hand).y_axis).normalize();
    let flat = Vec3::new(y.x, 0.0, y.z);
    let flat = if flat.length() < 0.2 { facing } else { flat };
    let mut along = flat.normalize();
    let r = &a.reach;
    let trail = r.trailing();
    if trail > 0.0 && r.heading != Vec3::ZERO {
        let fwd_part = along.dot(r.heading);
        if fwd_part > 0.0 {
            along = along.lerp(-r.heading, fwd_part * trail).normalize();
        }
    }
    let k = a.body_k;
    let mut hold = y * GRIP_DIST * k + along * DISC_R;
    if a.owf && r.rel_at > 0.0 {
        let palm = y * OWF_GRIP * k + Vec3::NEG_Y * OWF_UNDER * k;
        hold = hold.lerp(palm, smoothstep(0.0, OWF_TAKE * r.rel_at, a.throw_clock));
    }
    let w = r.snap();
    if w > 0.0 && r.heading != Vec3::ZERO {
        let mut to_aim = match r.aim {
            Some(aim) if r.free_arm => aim - hands_final,
            _ => r.heading * r.grip,
        };
        if trail > 0.0 && r.rel_at >= UNHURRIED_REL {
            to_aim += r.heading * (hold.dot(r.heading) - to_aim.dot(r.heading));
        }
        hold = hold.lerp(to_aim, w);
    }
    hands_final + hold
}
