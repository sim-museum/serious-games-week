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

#[cfg(test)]
mod tests {
    use super::*;

    fn shoulders(facing: Vec3) -> [Vec3; 2] {
        let right = facing.cross(Vec3::Y);
        let c = Vec3::new(0.0, 1.45, 0.0);
        [c + right * 0.19, c - right * 0.19]
    }

    #[test]
    fn the_hands_are_out_wide_the_elbows_soft_the_feet_wider() {
        for facing in [Vec3::Z, Vec3::X, Vec3::new(-0.6, 0.0, 0.8)] {
            let s = StanceIn { w: 1.0, t: 0.3, ..Default::default() };
            let sh = shoulders(facing);
            let t = stance_targets(&s, sh, [0.6, 0.6], facing);
            let right = facing.cross(Vec3::Y);
            let span = (t.hands[0] - t.hands[1]).dot(right);
            assert!(span > 1.0, "hands span {span:.2} m (her shoulders 0.38 m)");
            for i in 0..2 {
                assert!((t.hands[i] - sh[i]).dot(facing) > 0.1, "a hand forward of her shoulder");
                let d = t.hands[i].distance(sh[i]);
                assert!(d < 0.6 * 0.95 && d > 0.6 * 0.75, "the elbow softly bent: hand {d:.2} m off the shoulder");
                assert!(t.hands[i].y < sh[i].y && t.hands[i].y > 1.0, "hands between waist and shoulder: {:.2}", t.hands[i].y);
            }
            assert!((t.hands[0].y - t.hands[1].y).abs() > 0.05);
            assert!(t.feet_shift[0].dot(right) < -0.1 && t.feet_shift[1].dot(right) > 0.1);
        }
    }

    #[test]
    fn no_weight_no_spread_and_the_thrust_reaches_for_the_disc() {
        let f = Vec3::Z;
        let sh = shoulders(f);
        let t0 = stance_targets(&StanceIn::default(), sh, [0.6, 0.6], f);
        assert_eq!(t0.feet_shift, [Vec3::ZERO; 2]);
        assert_eq!(bob(&StanceIn::default()), 0.0);
        let disc = Vec3::new(0.5, 1.1, 0.8);
        let base = stance_targets(&StanceIn { w: 1.0, ..Default::default() }, sh, [0.6, 0.6], f);
        let s = StanceIn { w: 1.0, thrust: 1.0, thrust_at: disc, ..Default::default() };
        let t = stance_targets(&s, sh, [0.6, 0.6], f);
        assert!(t.hands[1].distance(disc) < base.hands[1].distance(disc) - 0.15, "the left hand darts at the disc");
        assert_eq!(t.hands[0], base.hands[0]);
        assert!(t.hands[1].distance(sh[1]) <= 0.6, "never past her reach");
    }
}
