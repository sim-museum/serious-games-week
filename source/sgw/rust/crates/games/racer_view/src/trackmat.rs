// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bake::{self, Grade};
use bevy::asset::{embedded_asset, Asset, Handle};
use bevy::image::Image;
use bevy::math::Vec4;
use bevy::pbr::{Material, MaterialPlugin};
use bevy::reflect::TypePath;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::prelude::{App, AlphaMode, Plugin};

pub const FOG_NEAR: f32 = 400.0;
pub const FOG_FAR: f32 = 2800.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light { Track, Object, Unlit, Glass, Sky, Dome }

#[derive(Clone, Copy, Debug, bevy::render::render_resource::ShaderType)]
pub struct Params { pub fog_col: Vec4, pub fog: Vec4, pub sun_col: Vec4, pub amb_sky: Vec4, pub light_dir: Vec4, pub up_factor: Vec4, pub misc: Vec4, pub shadow: Vec4,
    pub tint: Vec4 }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TrackKey { pub one_sided: bool, pub on_top: bool, pub near_half: bool }
impl From<&TrackMaterial> for TrackKey { fn from(m: &TrackMaterial) -> Self { TrackKey { one_sided: m.one_sided, on_top: m.on_top, near_half: m.near_half } } }

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(TrackKey)]
pub struct TrackMaterial {
    #[uniform(0)]
    pub p: Params,
    #[texture(1)]
    #[sampler(2)]
    pub tex: Option<Handle<Image>>,
    #[texture(3, sample_type = "float", filterable = false)]
    pub shadow_map: Option<Handle<Image>>,
    #[texture(4, sample_type = "float", filterable = false)]
    pub shadow_info: Option<Handle<Image>>,
    pub alpha: AlphaMode,
    pub one_sided: bool,
    pub on_top: bool,
    pub near_half: bool,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct TrackArrayMaterial {
    #[uniform(0)]
    pub p: Params,
    #[texture(1, dimension = "2d_array")]
    #[sampler(2)]
    pub tex: Option<Handle<Image>>,
    #[texture(3, sample_type = "float", filterable = false)]
    pub shadow_map: Option<Handle<Image>>,
    #[texture(4, sample_type = "float", filterable = false)]
    pub shadow_info: Option<Handle<Image>>,
}

impl TrackArrayMaterial {
    pub fn from_material(m: &TrackMaterial, array: Handle<Image>) -> Self {
        TrackArrayMaterial { p: m.p, tex: Some(array), shadow_map: m.shadow_map.clone(), shadow_info: m.shadow_info.clone() }
    }
}

impl Material for TrackArrayMaterial {
    fn fragment_shader() -> ShaderRef { ShaderRef::Path(bevy::asset::AssetPath::parse("embedded://racer_view/shaders/track.wesl")) }
    fn vertex_shader() -> ShaderRef { ShaderRef::Path(bevy::asset::AssetPath::parse("embedded://racer_view/shaders/track.wesl")) }
    fn alpha_mode(&self) -> AlphaMode { AlphaMode::Opaque }
    fn enable_shadows() -> bool { false }
    fn specialize(_p: &bevy::pbr::MaterialPipeline, d: &mut bevy::render::render_resource::RenderPipelineDescriptor, _l: &bevy::mesh::MeshVertexBufferLayoutRef, _k: bevy::pbr::MaterialPipelineKey<Self>) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        if let Some(f) = d.fragment.as_mut() { f.shader_defs.push("TEX_ARRAY".into()); }
        d.vertex.shader_defs.push("PART_CULL".into());
        Ok(())
    }
}

impl TrackMaterial {
    pub fn new(g: &Grade, light: Light, grade: (f32, f32), tex: Option<Handle<Image>>, mask: bool, alpha_mul: f32) -> Self {
        let l = bevy::math::Vec3::from(bake::LIGHTDIR).normalize();
        let mode = match light { Light::Track => 0.0, Light::Object => 1.0, Light::Unlit => 2.0, Light::Glass => 3.0, Light::Sky => 4.0, Light::Dome => 5.0 };
        TrackMaterial {
            p: Params {
                fog_col: Vec4::new(g.horizon[0], g.horizon[1], g.horizon[2], 1.0),
                fog: Vec4::new(FOG_NEAR, FOG_FAR, alpha_mul, mode),
                sun_col: Vec4::new(g.suncol[0], g.suncol[1], g.suncol[2], 1.0),
                amb_sky: Vec4::new(g.ambsky[0], g.ambsky[1], g.ambsky[2], 1.0),
                light_dir: Vec4::new(l.x, l.y, l.z, g.sat),
                up_factor: Vec4::ZERO,
                misc: Vec4::new(grade.0, if mask { 0.5 } else { 0.0 }, if tex.is_some() { 1.0 } else { 0.0 }, grade.1),
                shadow: Vec4::ZERO,
                tint: Vec4::ZERO,
            },
            tex, shadow_map: None, shadow_info: None,
            alpha: if alpha_mul < 1.0 { AlphaMode::Blend } else { AlphaMode::Opaque },
            one_sided: false, on_top: false, near_half: false,
        }
    }
}

impl TrackMaterial {
    pub fn sky_dome(g: &Grade, cloud: f32) -> Self {
        let mut m = Self::new(g, Light::Dome, (1.0, 0.0), None, false, 1.0);
        m.p.sun_col = Vec4::new(g.zenith[0], g.zenith[1], g.zenith[2], 1.0);
        m.p.up_factor = Vec4::new(cloud, 0.0, 0.0, 0.0);
        m
    }
}

pub fn sec_cull_sign() -> f32 {
    std::env::var("RV_SEC_CULL").ok().and_then(|v| v.parse::<f32>().ok()).map_or(1.0, |s| if s == 0.0 { 0.0 } else { s.signum() })
}

impl TrackMaterial {
    pub fn new_sky(g: &Grade, tex: Option<Handle<Image>>, tint: [f32; 3], key: bool) -> Self {
        let mut m = Self::new(g, Light::Sky, (1.0, 0.0), tex, true, 1.0);
        m.p.up_factor = Vec4::new(tint[0], tint[1], tint[2], if key { 1.0 } else { 0.0 });
        if key && crate::view::seam_clamp_on() { m.p.tint = Vec4::new(g.zenith[0], g.zenith[1], g.zenith[2], -1.0); }
        m
    }
    pub fn backdrop(mut self, one_sided: bool) -> Self { self.p.shadow.y = 1.0; self.one_sided = one_sided; self }
    pub fn sec_single_sided(mut self) -> Self {
        let s = sec_cull_sign();
        if s != 0.0 { self.p.shadow.z = 1.0; self.p.shadow.w = s; }
        self
    }
    pub fn with_shadow(mut self, s: &crate::shadow::ShadowHandles) -> Self {
        if std::env::var_os("RV_NOSHADOW").is_some() { return self; }
        self.shadow_map = Some(s.map.clone());
        self.shadow_info = Some(s.info.clone());
        self.p.shadow.x = 1.0;
        self
    }
}

pub fn helmet_tint(rgb: (u8, u8, u8)) -> Vec4 { Vec4::new(rgb.0 as f32 / 255.0, rgb.1 as f32 / 255.0, rgb.2 as f32 / 255.0, 1.0) }

impl TrackMaterial {
    pub fn over_all(mut self) -> Self { self.on_top = true; self.alpha = AlphaMode::Blend; self }
    pub fn near_half(mut self, on: bool) -> Self { self.near_half = on; self }
    pub fn helmet(mut self, rgb: (u8, u8, u8)) -> Self { self.set_helmet(rgb); self }
    pub fn set_helmet(&mut self, rgb: (u8, u8, u8)) { self.p.tint = helmet_tint(rgb); }
    pub fn new_car(g: &Grade, grade: (f32, f32), spec: f32, tex: Option<Handle<Image>>, mask: bool) -> Self {
        let mut m = Self::new(g, Light::Track, grade, tex, mask, 1.0);
        m.p.up_factor = Vec4::new(spec, 0.0, 0.0, 0.0);
        m
    }
}

impl Material for TrackMaterial {
    fn fragment_shader() -> ShaderRef { ShaderRef::Path(bevy::asset::AssetPath::parse("embedded://racer_view/shaders/track.wesl")) }
    fn vertex_shader() -> ShaderRef { ShaderRef::Path(bevy::asset::AssetPath::parse("embedded://racer_view/shaders/track.wesl")) }
    fn alpha_mode(&self) -> AlphaMode { self.alpha }
    fn enable_shadows() -> bool { false }
    fn specialize(_p: &bevy::pbr::MaterialPipeline, d: &mut bevy::render::render_resource::RenderPipelineDescriptor, _l: &bevy::mesh::MeshVertexBufferLayoutRef, k: bevy::pbr::MaterialPipelineKey<Self>) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        d.primitive.cull_mode = if k.bind_group_data.one_sided { Some(bevy::render::render_resource::Face::Back) } else { None };
        if k.bind_group_data.near_half { d.vertex.shader_defs.push("NEAR_HALF".into()); }
        if k.bind_group_data.on_top { if let Some(ds) = d.depth_stencil.as_mut() { ds.depth_compare = Some(bevy::render::render_resource::CompareFunction::Always); ds.depth_write_enabled = Some(false); } }
        Ok(())
    }
}

pub struct TrackMaterialPlugin;
impl Plugin for TrackMaterialPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/track.wesl");
        app.add_plugins(MaterialPlugin::<TrackMaterial>::default());
        app.add_plugins(MaterialPlugin::<TrackArrayMaterial>::default());
    }
}
