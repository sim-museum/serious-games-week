// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use bevy::mesh::{Mesh, VertexAttributeValues};
use bevy::prelude::*;
use racer_glue::placement::SpriteInst;
use std::collections::HashMap;

pub const REACH: f32 = 1300.0;
pub const MIRROR_REACH: f32 = 250.0;

#[derive(Component)]
pub struct SpriteCell { pub items: Vec<(Vec3, f32, f32, Option<[f32; 6]>)>, pub mesh: Handle<Mesh>, pub centre: Vec3, pub radius: f32 }

pub fn group(sprites: &[SpriteInst], cell: f32) -> Vec<(String, Vec<&SpriteInst>)> {
    let mut by: HashMap<(String, i32, i32), Vec<&SpriteInst>> = HashMap::new();
    for s in sprites { by.entry((s.tex.clone(), (s.pos[0] / cell).floor() as i32, (s.pos[2] / cell).floor() as i32)).or_default().push(s); }
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v.into_iter().map(|(k, s)| (k.0, s)).collect()
}

pub fn group_lap<'a>(sprites: &'a [SpriteInst], sets: &[i32], cell: f32, lap: Option<&racer_glue::lapwin::LapWin>) -> Vec<(String, i32, Vec<&'a SpriteInst>)> {
    let Some(lw) = lap else { return group(sprites, cell).into_iter().map(|(t, g)| (t, -1, g)).collect() };
    let mut by: HashMap<(String, i32, i32, i32), Vec<&SpriteInst>> = HashMap::new();
    for (si, s) in sprites.iter().enumerate() {
        if let Some(&k) = sets.get(si).filter(|&&k| k <= -2) {
            by.entry((s.tex.clone(), (s.pos[0] / cell).floor() as i32, (s.pos[2] / cell).floor() as i32, k)).or_default().push(s);
            continue;
        }
        let (s1, d1) = lw.line.near_d(s.pos[0] as f64, -(s.pos[2] as f64));
        let s2 = lw.line.near2(s.pos[0] as f64, -(s.pos[2] as f64), s1, d1, lw.near);
        let mut bs = vec![if s1.is_finite() { lw.bin_of(s1) } else { -1 }];
        if s2.is_finite() { let b = lw.bin_of(s2); if !bs.contains(&b) { bs.push(b); } }
        for b in bs { by.entry((s.tex.clone(), (s.pos[0] / cell).floor() as i32, (s.pos[2] / cell).floor() as i32, b)).or_default().push(s); }
    }
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v.into_iter().map(|(k, s)| (k.0, k.3, s)).collect()
}

pub fn quad(pos: Vec3, w: f32, h: f32, eye: Vec3, out: &mut Vec<[f32; 3]>) {
    let yaw = (eye.x - pos.x).atan2(eye.z - pos.z);
    let (c, sn) = (yaw.cos(), yaw.sin());
    let p = |lx: f32, ly: f32| [pos.x + c * w * lx, pos.y + h * ly, pos.z - sn * w * lx];
    let (a, b, cc, d) = (p(-0.5, 0.0), p(0.5, 0.0), p(0.5, 1.0), p(-0.5, 1.0));
    out.extend([a, b, cc, a, cc, d]);
}

pub fn corners(items: &[(Vec3, f32, f32, Option<[f32; 6]>)], eye: Vec3, out: &mut Vec<[f32; 3]>) {
    out.clear();
    for (pos, w, h, cross) in items {
        match cross {
            Some(t) => { quad(*pos, *w, *h, Vec3::new(t[0], t[1], t[2]), out); quad(*pos, *w, *h, Vec3::new(t[3], t[4], t[5]), out); }
            None => quad(*pos, *w, *h, eye, out),
        }
    }
}

pub fn cell_mesh(items: &[(Vec3, f32, f32, Option<[f32; 6]>)], ranks: &[u16]) -> Mesh {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::PrimitiveTopology;
    let mut pos = Vec::new();
    corners(items, Vec3::ZERO, &mut pos);
    let n = pos.len();
    let quad_uv = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let uv: Vec<[f32; 2]> = (0..n).map(|i| quad_uv[i % 6]).collect();
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; n]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    let mut col = Vec::with_capacity(n);
    for (i, it) in items.iter().enumerate() {
        let r = ranks.get(i).copied().unwrap_or(crate::bake::SPRITE_RANK);
        col.extend(std::iter::repeat([1.0, 1.0, 1.0, 2.0 + r as f32 / 64.0]).take(if it.3.is_some() { 12 } else { 6 }));
    }
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    m
}

pub fn same_bits(a: &[[f32; 3]], b: &[[f32; 3]]) -> bool { a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (0..3).all(|k| x[k].to_bits() == y[k].to_bits())) }

pub fn face_eye(cam: Query<&GlobalTransform, With<crate::view::MainCam>>, cells: Query<&SpriteCell>, mut meshes: ResMut<Assets<Mesh>>, mut buf: Local<Vec<[f32; 3]>>) {
    let Ok(c) = cam.single() else { return };
    let eye = c.translation();
    let fwd = c.forward().as_vec3();
    for cell in &cells {
        let d = eye.distance(cell.centre);
        if d > REACH + cell.radius + 20.0 { continue; }
        if d > MIRROR_REACH + 100.0 + cell.radius && fwd.dot(cell.centre - eye) < -cell.radius { continue; }
        corners(&cell.items, eye, &mut buf);
        if let Some(VertexAttributeValues::Float32x3(p)) = meshes.get(&cell.mesh).and_then(|m| m.attribute(Mesh::ATTRIBUTE_POSITION)) { if same_bits(p, &buf) { continue; } }
        let Some(mut mesh) = meshes.get_mut(&cell.mesh) else { continue };
        if let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) { if p.len() == buf.len() { p.copy_from_slice(&buf); } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_sprite_turns_its_face_to_the_eye_and_stands_on_its_base() {
        let mut v = Vec::new();
        quad(Vec3::new(10.0, 2.0, 5.0), 4.0, 6.0, Vec3::new(10.0, 50.0, 105.0), &mut v);
        assert_eq!(v.len(), 6);
        assert!((v[0][0] - 8.0).abs() < 1e-4 && (v[1][0] - 12.0).abs() < 1e-4 && (v[0][2] - 5.0).abs() < 1e-4);
        assert!((v[0][1] - 2.0).abs() < 1e-4 && (v[2][1] - 8.0).abs() < 1e-4);
        let mut w = Vec::new();
        quad(Vec3::new(0.0, 0.0, 0.0), 2.0, 1.0, Vec3::new(100.0, 0.0, 0.0), &mut w);
        assert!(w[0][0].abs() < 1e-3 && (w[0][2] + w[1][2]).abs() < 1e-3 && (w[0][2] - w[1][2]).abs() > 1.9);
    }
    #[test]
    fn a_crossed_bush_is_two_quads_that_do_not_follow_the_eye() {
        let items = vec![(Vec3::ZERO, 2.0, 2.0, Some([10.0, 0.0, 0.0, 0.0, 0.0, 10.0]))];
        let (mut a, mut b) = (Vec::new(), Vec::new());
        corners(&items, Vec3::new(500.0, 0.0, 0.0), &mut a);
        corners(&items, Vec3::new(0.0, 0.0, -500.0), &mut b);
        assert_eq!(a.len(), 12);
        assert_eq!(a, b);
    }
}
