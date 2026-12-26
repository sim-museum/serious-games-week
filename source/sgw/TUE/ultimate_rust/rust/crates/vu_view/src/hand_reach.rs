// SPDX-License-Identifier: MPL-2.0

use crate::skel::{smoothstep, two_bone_ik, BoneRig, Sk};
use bevy::prelude::*;

const LEAD_IN: f32 = 0.3;
const LEAD_OUT: f32 = 0.25;
const OWN_LEAD: f32 = 0.12;
const OWN_OUT: f32 = 0.1;
const SNAP: f32 = 0.07;
const FLICK_BACK: f32 = 0.16;
const FLICK_TURN: f32 = 0.08;
const FLICK_FAR: f32 = 40.0;
const FLICK_OUT: f32 = 0.3;
const SWING: f32 = 0.35;
const SWING_SHORT: f32 = 0.2;
const BACK_SHORT: f32 = 0.6;
const REACH_K: f32 = 0.96;
const LEAN_MAX: f32 = 0.6;

#[derive(Clone, Debug)]
pub struct ReachIn {
    pub aim: Option<Vec3>,
    pub rel_at: f32,
    pub clock: f32,
    pub huck: bool,
    pub trails: bool,
    pub swing_kind: bool,
    pub forehand: bool,
    pub heading: Vec3,
    pub grip: f32,
    pub stop_at: f32,
    pub own_windup: bool,
    pub free_arm: bool,
    pub flick: bool,
    pub clip_reaches: bool,
    pub mirrored: bool,
    pub arm: usize,
}

impl Default for ReachIn {
    fn default() -> Self {
        ReachIn {
            aim: None, rel_at: 0.0, clock: 0.0, huck: false, trails: false, swing_kind: false, forehand: false,
            heading: Vec3::ZERO, grip: 0.21, stop_at: f32::INFINITY, own_windup: false, free_arm: false, flick: false,
            clip_reaches: false, mirrored: false, arm: 0,
        }
    }
}

pub fn kind_flags(kind: &str) -> (bool, bool, bool) {
    let trails = matches!(kind, "backhand" | "pull");
    let swing = matches!(kind, "backhand" | "forehand" | "high_backhand" | "high_forehand" | "pull" | "pull_forehand");
    (trails, swing, kind.contains("forehand"))
}

impl ReachIn {
    #[allow(clippy::too_many_arguments)]
    pub fn reach(&mut self, point: Vec3, release_clock: f32, left: bool, kind: &str, heading: Vec3, to_middle: f32, lefty: bool) {
        self.heading = if heading.length() > 0.01 { Vec3::new(heading.x, 0.0, heading.z).normalize_or_zero() } else { Vec3::ZERO };
        self.grip = to_middle;
        self.mirrored = lefty;
        self.stop_at = f32::INFINITY;
        self.arm = left as usize;
        self.aim = Some(point);
        self.rel_at = release_clock;
        self.huck = false;
        (self.trails, self.swing_kind, self.forehand) = kind_flags(kind);
    }

    pub fn clear(&mut self) {
        self.aim = None;
    }

    pub fn weight(&self) -> f32 {
        self.weight_at(self.clock)
    }

    fn weight_at(&self, clock: f32) -> f32 {
        if self.aim.is_none() || self.free_arm {
            return 0.0;
        }
        if clock > self.stop_at {
            let w0 = self.weight_at(self.stop_at);
            return w0 * (1.0 - smoothstep(self.stop_at, self.stop_at + LEAD_OUT, clock));
        }
        let t = clock - self.rel_at;
        let lead = self.lead();
        let swing = self.swing();
        let start = lead + swing;
        if t < -start || t > self.out() {
            return 0.0;
        }
        if swing > 0.0 && t <= 0.0 {
            return smoothstep(-start, -lead, t);
        }
        if t <= 0.0 { smoothstep(-lead, 0.0, t) } else { 1.0 - smoothstep(0.0, self.out(), t) }
    }

    pub fn flick_angle(&self) -> f32 {
        let t = self.clock.min(self.stop_at) - self.rel_at;
        if t <= -FLICK_BACK || t >= FLICK_OUT {
            return 0.0;
        }
        if t < -FLICK_TURN {
            return FLICK_FAR * smoothstep(-FLICK_BACK, -FLICK_TURN, t);
        }
        if t < 0.0 {
            let k = (t + FLICK_TURN) / FLICK_TURN;
            return FLICK_FAR + (-FLICK_FAR - FLICK_FAR) * k;
        }
        -FLICK_FAR * (1.0 - smoothstep(0.0, FLICK_OUT, t))
    }

    fn lead(&self) -> f32 {
        if self.flick && !self.huck {
            FLICK_BACK
        } else if self.clip_reaches && !self.huck {
            OWN_LEAD
        } else {
            LEAD_IN
        }
    }

    fn out(&self) -> f32 {
        if self.clip_reaches && !self.huck { OWN_OUT } else { LEAD_OUT }
    }

    pub fn trailing(&self) -> f32 {
        if self.aim.is_none() || !self.trails || self.rel_at <= 0.0 {
            return 0.0;
        }
        (self.clock / (self.rel_at * 0.3)).clamp(0.0, 1.0)
    }

    pub fn snap(&self) -> f32 {
        if self.aim.is_none() {
            return 0.0;
        }
        smoothstep(-SNAP, 0.0, self.clock.min(self.stop_at) - self.rel_at)
    }

    fn swing(&self) -> f32 {
        if self.huck {
            SWING
        } else if self.own_windup || self.flick {
            0.0
        } else if self.swing_kind {
            SWING_SHORT
        } else {
            0.0
        }
    }

    fn backswing(&self, shoulder: Vec3, aim: Vec3) -> Vec3 {
        let to = Vec3::new(aim.x - shoulder.x, 0.0, aim.z - shoulder.z);
        let fwd = if self.heading != Vec3::ZERO {
            self.heading
        } else if to.length() > 0.05 {
            to.normalize()
        } else {
            Vec3::NEG_Z
        };
        let right = fwd.cross(Vec3::Y).normalize_or_zero() * if self.mirrored { -1.0 } else { 1.0 };
        let k = if self.huck { 1.0 } else { BACK_SHORT };
        if self.forehand {
            shoulder + right * 0.45 - fwd * 0.45 * k + Vec3::NEG_Y * 0.45 * k
        } else {
            shoulder - right * 0.5 * k.max(0.8) - fwd * 0.35 * k + Vec3::NEG_Y * 0.5 * k
        }
    }

    pub fn finish(&mut self) {
        if self.flick && self.clock - self.rel_at > FLICK_OUT {
            self.flick = false;
        }
        if self.weight() <= 0.0 && self.aim.is_some() && (self.clock - self.rel_at > self.out() || self.clock > self.stop_at + LEAD_OUT) {
            self.aim = None;
            self.stop_at = f32::INFINITY;
        }
    }
}

pub fn apply(rig: &mut BoneRig, sk: &mut Sk, r: &ReachIn, facing: Vec3, replant: bool) {
    let arm = r.arm.min(1);
    let b = rig.ix.arms[arm];
    if r.flick {
        let deg = r.flick_angle() * if r.mirrored { -1.0 } else { 1.0 };
        if deg != 0.0 {
            let up = sk.inv.transform_vector3(Vec3::Y).normalize();
            sk.rotate(b[2], Quat::from_axis_angle(up, (-deg).to_radians()));
        }
    }
    let w = r.weight();
    rig.reach_w = w;
    let Some(aim) = r.aim else { return };
    if w <= 0.0 {
        return;
    }
    let xf = sk.xf;
    let mut shoulder = sk.world(b[0]);
    let wrist = if r.heading != Vec3::ZERO { aim - r.heading * r.grip } else { aim };
    let mut goal = wrist;
    let t = r.clock.min(r.stop_at) - r.rel_at;
    if r.swing() > 0.0 && t < 0.0 {
        goal = r.backswing(shoulder, aim).lerp(wrist, smoothstep(-LEAD_IN, 0.0, t));
    }
    let short = shoulder.distance(goal) - rig.arm_len[arm] * REACH_K * xf.x_axis.truncate().length();
    if std::env::var("VU_BONE_DBG").is_ok() {
        eprintln!("reach dbg shoulder {shoulder:?} goal {goal:?} aim {aim:?} short {short:.3} arm_len {} k {} w {w:.2}", rig.arm_len[arm], xf.x_axis.truncate().length());
    }
    if short > 0.0 {
        let shift = (goal - shoulder).normalize_or_zero() * short.min(LEAN_MAX) * w;
        let o = sk.pos(rig.ix.hips) + sk.inv.transform_vector3(shift);
        sk.set_origin(rig.ix.hips, o);
        if replant {
            crate::foot_lock::replant(rig, sk, facing);
        }
        shoulder = sk.world(b[0]);
    }
    let elbow = sk.world(b[1]);
    let hand = sk.world(b[2]);
    rig.last_miss = goal - hand;
    let mid = (shoulder + goal) * 0.5;
    let mut out = elbow - (shoulder + hand) * 0.5;
    out.y = out.y.min(0.0);
    let pole = mid + if out.length() > 1e-3 { out.normalize() * 0.3 } else { Vec3::ZERO } + Vec3::NEG_Y * 0.35;
    two_bone_ik(sk, b[0], b[1], b[2], sk.to_skel(goal), sk.to_skel(pole), w);
}
