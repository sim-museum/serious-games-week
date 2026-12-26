// SPDX-License-Identifier: MPL-2.0

use crate::skel::{two_bone_ik, BoneRig, Sk};
use bevy::prelude::*;

const PLANT: f32 = 0.06;
const LIFT: f32 = 0.09;
const STRIDE: f32 = 0.45;
const EASE: f32 = 0.04;

pub fn apply(rig: &mut BoneRig, sk: &mut Sk, drop: f32, facing: Vec3, dt: f32, lock_on: bool) {
    let fwd = Vec3::new(facing.x, 0.0, facing.z).normalize_or_zero();
    let ix = rig.ix;
    let mut drop_s = 0.0;
    if drop > 0.001 {
        let k = sk.xf.y_axis.truncate().length();
        drop_s = drop / k.max(0.01);
        let p = sk.local_pos(ix.hips);
        sk.set_local_pos(ix.hips, p - Vec3::new(0.0, drop_s, 0.0));
    }
    for i in 0..2 {
        let [up, low, ft] = ix.legs[i];
        let foot_s = sk.pos(ft) + Vec3::new(0.0, drop_s, 0.0);
        let foot = sk.xf.transform_point3(foot_s);
        let knee = sk.world(low);
        let above = foot_s.y - rig.stand_h[i];
        if !rig.locked[i] && above < PLANT {
            rig.locked[i] = true;
            rig.lock_at[i] = foot;
        } else if rig.locked[i] {
            let l = rig.lock_at[i];
            let drift = Vec2::new(foot.x - l.x, foot.z - l.z).length();
            if above > LIFT || drift > STRIDE {
                rig.locked[i] = false;
            }
        }
        let goal = if lock_on && rig.locked[i] { 1.0 } else { 0.0 };
        let step = dt / EASE;
        rig.foot_w[i] += (goal - rig.foot_w[i]).clamp(-step, step);
        let l = rig.lock_at[i];
        let held = Vec3::new(l.x, foot.y, l.z);
        let target = foot.lerp(held, rig.foot_w[i]);
        rig.foot_target[i] = target;
        let pole = knee + fwd * 0.6 + Vec3::new(0.0, 0.1, 0.0);
        two_bone_ik(sk, up, low, ft, sk.to_skel(target), sk.to_skel(pole), 1.0);
    }
}

pub fn replant(rig: &BoneRig, sk: &mut Sk, facing: Vec3) {
    let fwd = Vec3::new(facing.x, 0.0, facing.z).normalize_or_zero();
    for i in 0..2 {
        let [up, low, ft] = rig.ix.legs[i];
        let pole = sk.world(low) + fwd * 0.6 + Vec3::new(0.0, 0.1, 0.0);
        two_bone_ik(sk, up, low, ft, sk.to_skel(rig.foot_target[i]), sk.to_skel(pole), 1.0);
    }
}
