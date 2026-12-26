// SPDX-License-Identifier: MPL-2.0

use crate::skel::{BoneRig, Sk};
use bevy::prelude::*;

const SHOULDERS: f32 = 14.0;
const BREATH: [f32; 2] = [0.22, 0.6];
const BREATH_DEPTH: [f32; 2] = [2.0, 1.0];
const HEAD_DROP: f32 = 28.0;

fn lerpf(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn apply(rig: &mut BoneRig, sk: &mut Sk, nerves: f32, slump: f32, dt: f32) {
    let rate = lerpf(BREATH[0], BREATH[1], nerves);
    rig.comp_phase = (rig.comp_phase + dt * rate * std::f32::consts::TAU) % std::f32::consts::TAU;
    let breath = 0.5 - 0.5 * rig.comp_phase.cos();
    let depth = lerpf(BREATH_DEPTH[0], BREATH_DEPTH[1], nerves);
    let ix = rig.ix;
    let rot = |sk: &mut Sk, b: usize, axis: Vec3, angle: f32| {
        if angle.abs() >= 1e-5 {
            sk.rotate(b, Quat::from_axis_angle(axis, angle));
        }
    };
    rot(sk, ix.spine1, Vec3::X, -(depth * breath).to_radians());
    let up = (SHOULDERS * nerves + 1.5 * breath).to_radians();
    rot(sk, ix.shoulder[0], Vec3::Z, up);
    rot(sk, ix.shoulder[1], Vec3::Z, -up);
    if slump > 0.0 {
        rot(sk, ix.neck1, Vec3::X, (HEAD_DROP * slump).to_radians());
    }
}
