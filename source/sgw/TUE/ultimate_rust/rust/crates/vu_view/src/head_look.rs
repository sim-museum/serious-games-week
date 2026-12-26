// SPDX-License-Identifier: MPL-2.0

use crate::skel::{signed_angle_to, BoneRig, Sk};
use bevy::prelude::*;

const LIMIT: f32 = 80.0 * std::f32::consts::PI / 180.0;
const NECK_SHARE: f32 = 0.4;
const EASE: f32 = 0.25;

pub fn apply(rig: &mut BoneRig, sk: &mut Sk, target: Vec3, looking: bool, facing: Vec3, dt: f32) {
    let goal = if looking { 1.0 } else { 0.0 };
    let step = dt / EASE;
    rig.head_w += (goal - rig.head_w).clamp(-step, step);
    if rig.head_w <= 0.001 {
        return;
    }
    let up = sk.inv.transform_vector3(Vec3::Y).normalize();
    let mut fwd = sk.inv.transform_vector3(facing);
    let h = sk.pos(rig.ix.head);
    let mut to = sk.to_skel(target) - h;
    fwd -= up * fwd.dot(up);
    to -= up * to.dot(up);
    if fwd.length() < 1e-4 || to.length() < 0.3 {
        return;
    }
    let a = signed_angle_to(fwd, to, up).clamp(-LIMIT, LIMIT) * rig.head_w;
    for (b, share) in [(rig.ix.neck, NECK_SHARE), (rig.ix.head, 1.0 - NECK_SHARE)] {
        sk.rotate(b, Quat::from_axis_angle(up, a * share));
    }
}
