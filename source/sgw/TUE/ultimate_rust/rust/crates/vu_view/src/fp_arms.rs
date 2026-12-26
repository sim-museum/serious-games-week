// SPDX-License-Identifier: MPL-2.0

use crate::bodies::Body;
use crate::headset::Headset;
use crate::skel::BoneRig;
use bevy::prelude::*;

pub const HAND_LEN: f32 = 0.17;
const R_UPPER: f32 = 0.042;
const R_FORE: f32 = 0.033;
const HAND_W: f32 = 0.05;
const HAND_T: f32 = 0.02;
const SHOW_FROM: f32 = 0.05;

#[derive(Component)]
pub struct FpArm {
    pub side: usize,
    pub part: usize,
}

#[derive(Resource)]
struct ArmLook {
    cyl: Handle<Mesh>,
    cube: Handle<Mesh>,
    sleeve: [Handle<StandardMaterial>; 2],
    skin: Handle<StandardMaterial>,
}

pub fn arms_shown(on: bool, who: Option<usize>, body: usize, catch_w: f32) -> bool {
    on && who == Some(body) && catch_w > SHOW_FROM
}

pub fn limb(a: Vec3, b: Vec3, r: f32) -> Transform {
    let d = b - a;
    let len = d.length().max(1e-4);
    Transform { translation: (a + b) * 0.5, rotation: Quat::from_rotation_arc(Vec3::Y, d / len), scale: Vec3::new(r, len, r) }
}

pub struct FpArmsPlugin;

impl Plugin for FpArmsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_arms).add_systems(
            PostUpdate,
            update_arms.after(crate::bodies::BoneAdjust).before(TransformSystems::Propagate),
        );
    }
}

fn spawn_arms(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let m = |c: Color| StandardMaterial { base_color: c, perceptual_roughness: 0.85, ..default() };
    let look = ArmLook {
        cyl: meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(10)),
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        sleeve: [mats.add(m(Color::srgb(0.92, 0.93, 0.96))), mats.add(m(Color::srgb(0.55, 0.1, 0.16)))],
        skin: mats.add(m(Color::srgb(0.74, 0.55, 0.42))),
    };
    for side in 0..2 {
        for part in 0..3 {
            let (mesh, mat) = match part {
                0 => (look.cyl.clone(), look.sleeve[0].clone()),
                1 => (look.cyl.clone(), look.skin.clone()),
                _ => (look.cube.clone(), look.skin.clone()),
            };
            commands.spawn((FpArm { side, part }, Mesh3d(mesh), MeshMaterial3d(mat), Transform::default(), Visibility::Hidden));
        }
    }
    commands.insert_resource(look);
}

fn update_arms(
    hs: Res<Headset>,
    look: Option<Res<ArmLook>>,
    rigs: Query<(&Body, &BoneRig)>,
    mut arms: Query<(&FpArm, &mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let Some(look) = look else { return };
    let rig = rigs.iter().find(|(b, r)| r.placed && arms_shown(hs.on, hs.who, b.0, r.catch_w));
    for (arm, mut tf, mut vis, mut mat) in &mut arms {
        let Some((body, rig)) = rig else {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
            continue;
        };
        let j = &rig.arm_joints[arm.side];
        *tf = match arm.part {
            0 => limb(j[0], j[1], R_UPPER),
            1 => limb(j[1], j[2], R_FORE),
            _ => {
                let d = j[3] - j[2];
                let len = d.length().max(1e-4);
                Transform { translation: (j[2] + j[3]) * 0.5, rotation: Quat::from_rotation_arc(Vec3::Y, d / len), scale: Vec3::new(HAND_W, len, HAND_T) }
            }
        };
        if arm.part == 0 {
            let team = (body.0 / vu_sim::match_::PLAYERS as usize).min(1);
            mat.0 = look.sleeve[team].clone();
        }
        *vis = Visibility::Visible;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arms_show_only_for_her_own_catch_in_the_headset_view() {
        assert!(arms_shown(true, Some(3), 3, 0.6));
        assert!(!arms_shown(false, Some(3), 3, 0.6), "the view is off: the body is drawn whole");
        assert!(!arms_shown(true, Some(3), 4, 0.6), "not hers");
        assert!(!arms_shown(true, Some(3), 3, 0.0), "no catch playing: nothing in front of her eyes");
    }

    #[test]
    fn a_limb_lies_between_its_two_joints() {
        let (a, b) = (Vec3::new(0.1, 1.4, 0.0), Vec3::new(0.5, 1.5, 0.3));
        let t = limb(a, b, 0.04);
        let top = t.transform_point(Vec3::new(0.0, 0.5, 0.0));
        let bot = t.transform_point(Vec3::new(0.0, -0.5, 0.0));
        assert!(top.distance(b) < 1e-4 && bot.distance(a) < 1e-4, "{top:?} {bot:?}");
        assert!((t.scale.y - a.distance(b)).abs() < 1e-5);
    }
}
