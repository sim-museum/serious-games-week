// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::math::{Mat4, Vec3};
use bevy::prelude::Handle;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub const SIZE: u32 = 2050;
pub const RADIUS: f32 = 35.0;
pub const DEPTH: f32 = 120.0;
pub const NEAR: f32 = 1.0;
pub const NORMAL_OFFSET: f32 = 0.07;
pub const BIAS_K: f32 = 0.15;

#[derive(Clone)]
pub struct ShadowHandles { pub map: Handle<Image>, pub info: Handle<Image> }

pub fn new_map() -> Image { Image::new_target_texture(SIZE, SIZE, TextureFormat::Rgba8Unorm, Some(TextureFormat::Rgba8UnormSrgb)) }

pub const INFO_TEXELS: u32 = 5 + 1 + MAX_CONTACTS as u32;
pub const MAX_CONTACTS: usize = 32;
pub const CONTACT_K: [f32; 3] = [0.45, 0.34, 0.35];

pub fn new_info() -> Image {
    Image::new(Extent3d { width: INFO_TEXELS, height: 1, depth_or_array_layers: 1 }, TextureDimension::D2, info_bytes(Mat4::IDENTITY, &[]), TextureFormat::Rgba32Float, RenderAssetUsages::default())
}

pub fn eye(center: Vec3, sun: Vec3) -> Vec3 { center + sun.normalize() * (DEPTH / 2.0) }

pub fn light_matrix(center: Vec3, sun: Vec3) -> Mat4 {
    let up = if sun.normalize().y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
    Mat4::orthographic_rh(-RADIUS, RADIUS, -RADIUS, RADIUS, NEAR, DEPTH) * Mat4::look_at_rh(eye(center, sun), center, up)
}

pub fn info_bytes(m: Mat4, contacts: &[Vec3]) -> Vec<u8> {
    let mut f: Vec<f32> = m.to_cols_array().to_vec();
    f.extend([1.0 / SIZE as f32, NORMAL_OFFSET, BIAS_K, SIZE as f32]);
    let n = contacts.len().min(MAX_CONTACTS);
    f.extend([n as f32, CONTACT_K[0], CONTACT_K[1], CONTACT_K[2]]);
    for i in 0..MAX_CONTACTS { let c = contacts.get(i).copied().unwrap_or(Vec3::ZERO); f.extend([c.x, c.y, c.z, 0.0]); }
    f.iter().flat_map(|v| v.to_le_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_box_centre_maps_to_the_middle_of_the_map_half_way_down_the_light() {
        let sun = Vec3::new(0.4, 1.0, 0.25);
        let c = Vec3::new(120.0, 3.0, -40.0);
        let p = light_matrix(c, sun).project_point3(c);
        assert!(p.x.abs() < 1e-4 && p.y.abs() < 1e-4, "{p:?}");
        assert!((p.z - (DEPTH / 2.0 - NEAR) / (DEPTH - NEAR)).abs() < 1e-3, "{p:?}");
        let q = light_matrix(c, sun).project_point3(c + sun.normalize() * 5.0);
        assert!(q.z < p.z);
        let side = sun.normalize().cross(Vec3::Y).normalize();
        assert!((light_matrix(c, sun).project_point3(c + side * RADIUS).x.abs() - 1.0).abs() < 1e-4);
    }
    #[test]
    fn the_info_row_is_the_box_the_contact_constants_and_the_contact_points() {
        assert_eq!(info_bytes(Mat4::IDENTITY, &[]).len(), INFO_TEXELS as usize * 16);
        assert_eq!(info_bytes(Mat4::IDENTITY, &[Vec3::ONE; 40]).len(), INFO_TEXELS as usize * 16);
    }
}
