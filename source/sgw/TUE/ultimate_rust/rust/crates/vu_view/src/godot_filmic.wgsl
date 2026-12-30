// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
struct FullscreenVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

struct Params {
    white: f32,
    exposure: f32,
    pad0: f32,
    pad1: f32,
};

@group(0) @binding(0) var in_texture: texture_2d<f32>;
@group(0) @binding(1) var in_sampler: sampler;
@group(0) @binding(2) var<uniform> params: Params;

fn filmic(c: vec3<f32>, w: f32) -> vec3<f32> {
    let bias = 2.0;
    let A = 0.22 * bias * bias;
    let B = 0.30 * bias;
    let C = 0.10;
    let D = 0.20;
    let E = 0.01;
    let F = 0.30;
    let ct = ((c * (A * c + C * B) + D * E) / (c * (A * c + B) + D * F)) - E / F;
    let wt = ((w * (A * w + C * B) + D * E) / (w * (A * w + B) + D * F)) - E / F;
    return ct / wt;
}

@fragment
fn fs_main(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let src = textureSample(in_texture, in_sampler, in.uv);
    let c = max(src.rgb * params.exposure, vec3<f32>(0.0));
    return vec4<f32>(filmic(c, params.white), src.a);
}
