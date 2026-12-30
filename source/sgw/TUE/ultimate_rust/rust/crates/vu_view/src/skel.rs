// SPDX-License-Identifier: MPL-2.0

use bevy::prelude::*;
use std::collections::HashMap;

pub const BONES: [&str; 31] = [
    "Hips", "LHipJoint", "LeftUpLeg", "LeftLeg", "LeftFoot", "LeftToeBase", "RHipJoint", "RightUpLeg", "RightLeg",
    "RightFoot", "RightToeBase", "LowerBack", "Spine", "Spine1", "Neck", "Neck1", "Head", "LeftShoulder", "LeftArm",
    "LeftForeArm", "LeftHand", "LeftFingerBase", "LeftHandFinger1", "LThumb", "RightShoulder", "RightArm",
    "RightForeArm", "RightHand", "RightFingerBase", "RightHandFinger1", "RThumb",
];

#[derive(Clone, Copy, Default, Debug)]
pub struct Idx {
    pub hips: usize,
    pub spine1: usize,
    pub neck: usize,
    pub neck1: usize,
    pub head: usize,
    pub shoulder: [usize; 2],
    pub legs: [[usize; 3]; 2],
    pub arms: [[usize; 3]; 2],
    pub finger: usize,
    pub toes: [usize; 2],
}

#[derive(Component)]
pub struct BoneRig {
    pub ents: Vec<Entity>,
    pub parent: Vec<usize>,
    pub rest: Vec<Transform>,
    pub armature: Entity,
    pub ix: Idx,
    pub arm_len: [f32; 2],
    pub stand_h: [f32; 2],
    pub locked: [bool; 2],
    pub lock_at: [Vec3; 2],
    pub foot_w: [f32; 2],
    pub foot_target: [Vec3; 2],
    pub head_w: f32,
    pub grip_w: f32,
    pub grip_last: crate::grip::GripKind,
    pub comp_phase: f32,
    pub hands: [Vec3; 2],
    pub disc_held: Vec3,
    pub feet: [Vec3; 2],
    pub head_pos: Vec3,
    pub toes_w: [Vec3; 2],
    pub last_miss: Vec3,
    pub reach_w: f32,
    pub placed: bool,
    pub arm_joints: [[Vec3; 4]; 2],
    pub catch_w: f32,
}

const NO: usize = usize::MAX;

impl BoneRig {
    pub fn build(
        model: Entity,
        children: &Query<&Children>,
        names: &Query<&Name>,
        transforms: &Query<(&Transform, Option<&ChildOf>)>,
    ) -> Option<BoneRig> {
        let named = |e: Entity| names.get(e).ok().map(|n| n.as_str().to_string());
        let hips_e = children.iter_descendants(model).find(|e| named(*e).as_deref() == Some("Hips"))?;
        let armature = transforms.get(hips_e).ok()?.1?.parent();
        let mut ents = vec![];
        let mut parent = vec![];
        let mut stack = vec![(hips_e, NO)];
        let mut pre = vec![];
        while let Some((e, p)) = stack.pop() {
            let Some(n) = named(e) else { continue };
            if !BONES.contains(&n.as_str()) {
                continue;
            }
            let me = ents.len();
            ents.push(e);
            parent.push(p);
            pre.push(n);
            if let Ok(ch) = children.get(e) {
                for c in ch.iter().rev() {
                    stack.push((c, me));
                }
            }
        }
        let map: HashMap<&str, usize> = pre.iter().enumerate().map(|(i, n)| (n.as_str(), i)).collect();
        let f = |n: &str| map.get(n).copied();
        let ix = Idx {
            hips: f("Hips")?,
            spine1: f("Spine1")?,
            neck: f("Neck")?,
            neck1: f("Neck1")?,
            head: f("Head")?,
            shoulder: [f("LeftShoulder")?, f("RightShoulder")?],
            legs: [[f("LeftUpLeg")?, f("LeftLeg")?, f("LeftFoot")?], [f("RightUpLeg")?, f("RightLeg")?, f("RightFoot")?]],
            arms: [[f("RightArm")?, f("RightForeArm")?, f("RightHand")?], [f("LeftArm")?, f("LeftForeArm")?, f("LeftHand")?]],
            finger: f("RightHandFinger1")?,
            toes: [f("LeftToeBase")?, f("RightToeBase")?],
        };
        let rest: Vec<Transform> = ents.iter().map(|e| transforms.get(*e).map(|t| *t.0).unwrap_or_default()).collect();
        let mut rig = BoneRig {
            ents, parent, rest, armature, ix, arm_len: [0.0; 2], stand_h: [0.0; 2],
            locked: [false; 2], lock_at: [Vec3::ZERO; 2], foot_w: [0.0; 2], foot_target: [Vec3::ZERO; 2], head_w: 0.0, head_pos: Vec3::ZERO, grip_w: 0.0,
            grip_last: crate::grip::GripKind::None, comp_phase: 0.0, hands: [Vec3::ZERO; 2], disc_held: Vec3::ZERO,
            feet: [Vec3::ZERO; 2], toes_w: [Vec3::ZERO; 2], last_miss: Vec3::ZERO, reach_w: 0.0, placed: false, arm_joints: [[Vec3::ZERO; 4]; 2], catch_w: 0.0,
        };
        let g = rig.rest_globals();
        for i in 0..2 {
            let p = |k: usize| g[k].w_axis.truncate();
            let a = ix.arms[i];
            rig.arm_len[i] = p(a[0]).distance(p(a[1])) + p(a[1]).distance(p(a[2]));
            rig.stand_h[i] = p(ix.legs[i][2]).y;
        }
        Some(rig)
    }

    fn rest_globals(&self) -> Vec<Mat4> {
        let mut g: Vec<Mat4> = Vec::with_capacity(self.ents.len());
        for i in 0..self.ents.len() {
            let l = self.rest[i].to_matrix();
            g.push(if self.parent[i] == NO { l } else { g[self.parent[i]] * l });
        }
        g
    }
}

pub struct Sk {
    parent: Vec<usize>,
    local: Vec<Transform>,
    pub glob: Vec<Mat4>,
    dirty: Vec<bool>,
    pub xf: Mat4,
    pub inv: Mat4,
}

impl Sk {
    pub fn read(rig: &BoneRig, tf: &Query<&mut Transform>, parents: &Query<&ChildOf>) -> Option<Sk> {
        let local: Vec<Transform> = rig.ents.iter().map(|e| tf.get(*e).copied()).collect::<Result<_, _>>().ok()?;
        let mut m = Mat4::IDENTITY;
        let mut e = rig.armature;
        loop {
            m = tf.get(e).ok()?.to_matrix() * m;
            match parents.get(e) {
                Ok(p) => e = p.parent(),
                Err(_) => break,
            }
        }
        let n = local.len();
        let mut sk = Sk { parent: rig.parent.clone(), local, glob: vec![Mat4::IDENTITY; n], dirty: vec![false; n], xf: m, inv: m.inverse() };
        sk.refresh(0);
        Some(sk)
    }

    fn refresh(&mut self, from: usize) {
        for i in from..self.local.len() {
            let l = self.local[i].to_matrix();
            self.glob[i] = if self.parent[i] == NO { l } else { self.glob[self.parent[i]] * l };
        }
    }

    pub fn write(&self, rig: &BoneRig, tf: &mut Query<&mut Transform>) {
        for i in 0..self.local.len() {
            if self.dirty[i] {
                if let Ok(mut t) = tf.get_mut(rig.ents[i]) {
                    *t = self.local[i];
                }
            }
        }
    }

    pub fn pos(&self, i: usize) -> Vec3 {
        self.glob[i].w_axis.truncate()
    }
    pub fn world(&self, i: usize) -> Vec3 {
        self.xf.transform_point3(self.pos(i))
    }
    pub fn basis(&self, i: usize) -> Mat3 {
        Mat3::from_mat4(self.glob[i])
    }

    pub fn set_global(&mut self, i: usize, m: Mat4) {
        let pg = if self.parent[i] == NO { Mat4::IDENTITY } else { self.glob[self.parent[i]] };
        self.local[i] = Transform::from_matrix(pg.inverse() * m);
        self.dirty[i] = true;
        self.glob[i] = m;
        self.refresh(i + 1);
    }

    pub fn rotate(&mut self, i: usize, q: Quat) {
        let b = Mat3::from_quat(q) * self.basis(i);
        self.set_basis(i, b);
    }

    pub fn set_basis(&mut self, i: usize, b: Mat3) {
        let mut m = self.glob[i];
        m.x_axis = b.x_axis.extend(0.0);
        m.y_axis = b.y_axis.extend(0.0);
        m.z_axis = b.z_axis.extend(0.0);
        self.set_global(i, m);
    }

    pub fn set_origin(&mut self, i: usize, o: Vec3) {
        let mut m = self.glob[i];
        m.w_axis = o.extend(1.0);
        self.set_global(i, m);
    }

    pub fn set_local_pos(&mut self, i: usize, p: Vec3) {
        self.local[i].translation = p;
        self.dirty[i] = true;
        self.refresh(i);
    }
    pub fn local_pos(&self, i: usize) -> Vec3 {
        self.local[i].translation
    }
    pub fn set_local_rot(&mut self, i: usize, q: Quat) {
        self.local[i].rotation = q;
        self.dirty[i] = true;
        self.refresh(i);
    }
    pub fn local_rot(&self, i: usize) -> Quat {
        self.local[i].rotation
    }
    pub fn to_skel(&self, world: Vec3) -> Vec3 {
        self.inv.transform_point3(world)
    }
}

pub fn signed_angle_to(a: Vec3, to: Vec3, axis: Vec3) -> f32 {
    let ang = a.normalize().dot(to.normalize()).clamp(-1.0, 1.0).acos();
    if a.cross(to).dot(axis) < 0.0 { -ang } else { ang }
}

pub fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    if (to - from).abs() < 1e-9 {
        return if x < from { 0.0 } else { 1.0 };
    }
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn two_bone_ik(sk: &mut Sk, root: usize, mid: usize, end: usize, target: Vec3, pole: Vec3, influence: f32) {
    let w = influence.clamp(0.0, 1.0);
    if w <= 0.0 {
        return;
    }
    let (a, b, c) = (sk.pos(root), sk.pos(mid), sk.pos(end));
    let (l1, l2) = ((b - a).length(), (c - b).length());
    let to = target - a;
    let d = to.length();
    if l1 < 1e-5 || l2 < 1e-5 || d < 1e-5 {
        return;
    }
    let dir = to / d;
    let dc = d.clamp((l1 - l2).abs() + 1e-4, l1 + l2 - 1e-4);
    let x = (l1 * l1 - l2 * l2 + dc * dc) / (2.0 * dc);
    let h = (l1 * l1 - x * x).max(0.0).sqrt();
    let mut pv = pole - a;
    pv -= dir * pv.dot(dir);
    if pv.length() < 1e-4 {
        pv = (b - a) - dir * (b - a).dot(dir);
    }
    if pv.length() < 1e-6 {
        pv = dir.any_orthonormal_vector();
    }
    let nb = a + dir * x + pv.normalize() * h;
    let nc = a + dir * dc;
    let q1 = Quat::from_rotation_arc((b - a) / l1, (nb - a) / l1);
    let c1 = a + q1 * (c - a);
    let q2 = Quat::from_rotation_arc((c1 - nb).normalize(), (nc - nb).normalize());
    let bm = sk.basis(mid);
    sk.rotate(root, Quat::IDENTITY.slerp(q1, w));
    sk.set_basis(mid, Mat3::from_quat(Quat::IDENTITY.slerp(q2 * q1, w)) * bm);
}
