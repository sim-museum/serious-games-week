// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_bindings::mesh,
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::position_world_to_clip,
};

struct Params {
    fog_col: vec4<f32>,
    fog: vec4<f32>,
    sun_col: vec4<f32>,
    amb_sky: vec4<f32>,
    light_dir: vec4<f32>,
    up_factor: vec4<f32>,
    misc: vec4<f32>,
    shadow: vec4<f32>,
    tint: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> p: Params;
@if(TEX_ARRAY)
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var tex: texture_2d_array<f32>;
@if(!TEX_ARRAY)
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var tex_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var shadow_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var shadow_info: texture_2d<f32>;

fn map_depth(px: vec2<i32>) -> f32 {
    let s = textureLoad(shadow_map, px, 0);
    return (round(s.r * 255.0) * 256.0 + round(s.g * 255.0)) / 65535.0;
}

fn shadow_lit(wp: vec3<f32>, n: vec3<f32>) -> f32 {
    let c0 = textureLoad(shadow_info, vec2<i32>(0, 0), 0);
    let c1 = textureLoad(shadow_info, vec2<i32>(1, 0), 0);
    let c2 = textureLoad(shadow_info, vec2<i32>(2, 0), 0);
    let c3 = textureLoad(shadow_info, vec2<i32>(3, 0), 0);
    let q = textureLoad(shadow_info, vec2<i32>(4, 0), 0);
    let ndl = clamp(dot(n, p.light_dir.xyz), 0.0, 1.0);
    let w = vec4<f32>(wp + n * q.y * (1.0 - ndl), 1.0);
    let ls = c0 * w.x + c1 * w.y + c2 * w.z + c3;
    let lp = vec3<f32>(ls.x * 0.5 + 0.5, 0.5 - ls.y * 0.5, ls.z);
    if (lp.z > 1.0 || lp.x < 0.0 || lp.x > 1.0 || lp.y < 0.0 || lp.y > 1.0) { return 1.0; }
    let bias = q.z * max(0.0035 * (1.0 - ndl), 0.0018);
    let base = vec2<i32>(floor(lp.xy * q.w));
    let hi = vec2<i32>(i32(q.w) - 1);
    var s = 0.0;
    for (var x = -1; x <= 1; x++) {
        for (var y = -1; y <= 1; y++) {
            let px = clamp(base + vec2<i32>(x, y), vec2<i32>(0), hi);
            if (lp.z - bias <= map_depth(px)) { s += 1.0; }
        }
    }
    s = s / 9.0;
    let e = abs(lp.xy - vec2<f32>(0.5));
    return mix(s, 1.0, smoothstep(0.28, 0.5, max(e.x, e.y)));
}

fn contact_occ(wp: vec3<f32>, n: vec3<f32>) -> f32 {
    if (n.y <= 0.3) { return 0.0; }
    let k = textureLoad(shadow_info, vec2<i32>(5, 0), 0);
    var occ = 0.0;
    for (var i = 0; i < 32; i++) {
        if (f32(i) >= k.x) { break; }
        let cp = textureLoad(shadow_info, vec2<i32>(6 + i, 0), 0);
        let d = wp - cp.xyz;
        if (abs(d.y) >= k.w || dot(d.xz, d.xz) >= k.z * k.z) { continue; }
        occ = max(occ, (1.0 - smoothstep(0.0, k.z, length(d.xz))) * (1.0 - smoothstep(0.0, k.w, abs(d.y))));
    }
    return k.y * occ;
}

fn to_display(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}
fn sky_hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn sky_noise(q: vec2<f32>) -> f32 {
    let i = floor(q);
    var f = fract(q);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(sky_hash(i), sky_hash(i + vec2<f32>(1.0, 0.0)), f.x), mix(sky_hash(i + vec2<f32>(0.0, 1.0)), sky_hash(i + vec2<f32>(1.0, 1.0)), f.x), f.y);
}
fn sky_fbm(q0: vec2<f32>) -> f32 {
    var v = 0.0;
    var a = 0.55;
    var q = q0;
    for (var k = 0; k < 5; k = k + 1) { v = v + a * sky_noise(q); q = q * 2.03 + vec2<f32>(1.7, 9.2); a = a * 0.5; }
    return v;
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);
@if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex_no_morph.instance_index);
@if(VERTEX_POSITIONS)
    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
@if(VERTEX_POSITIONS)
    out.position = position_world_to_clip(out.world_position.xyz);
@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_COLORS)
    out.color = vertex.color;
@if(VERTEX_COLORS && VERTEX_POSITIONS)
    if (view.viewport.z < 2049.5 || view.viewport.z > 2050.5) {
        let a = vertex.color.a;
        let lift = select((a - 1.0) * 64.0 * 1.9073486328125e-6, (a - 2.0) * 64.0 * 2.384185791015625e-7, a >= 1.999);
        out.position.z = out.position.z * (1.0 + lift);
    }
@if(NEAR_HALF && VERTEX_POSITIONS)
    out.position.z = 0.5 * out.position.w + 0.5 * out.position.z;
@if(PART_CULL && VERTEX_TANGENTS && VERTEX_POSITIONS)
    if (!(length(view.world_position - vertex.tangent.xyz) < vertex.tangent.w)) { out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0); }
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var t = vec4<f32>(1.0);
    if (p.misc.z > 0.5) {
        @if(TEX_ARRAY) { t = textureSample(tex, tex_sampler, in.uv, i32(round(in.uv_b.x))); }
        @if(!TEX_ARRAY) { t = textureSample(tex, tex_sampler, in.uv); }
    }
    if (p.shadow.y > 0.5) {
        let gv = abs(dot(normalize(in.world_normal), normalize(view.world_position - in.world_position.xyz)));
        t.a = t.a * smoothstep(0.05, 0.32, gv);
    }
    if (p.shadow.z > 0.5 && is_front == (p.shadow.w > 0.0)) { discard; }
    if (p.misc.y > 0.0 && t.a < p.misc.y) { discard; }
    if (p.fog.w > 2.5 && p.fog.w < 3.5) {
        let dd = in.color.xy - vec2<f32>(0.5);
        if (dot(dd, dd) > 0.25) { discard; }
        var og: FragmentOutput;
        og.color = vec4<f32>(t.rgb, 1.0);
        return og;
    }
    if (p.fog.w > 4.5) {
        let dir = normalize(in.world_position.xyz - view.world_position);
        let ty = clamp(dir.y, 0.0, 1.0);
        var col = mix(p.fog_col.rgb, p.sun_col.rgb, sqrt(ty));
        var sun = pow(max(dot(dir, normalize(p.light_dir.xyz)), 0.0), 200.0);
        if (dir.y > 0.01) {
            let cp = (view.world_position.xz + dir.xz / dir.y * 1400.0) * 0.0011;
            let c = sky_fbm(cp);
            let cov = smoothstep(0.52, 0.82, c) * smoothstep(0.015, 0.22, dir.y) * p.up_factor.x;
            col = mix(col, mix(vec3<f32>(0.75, 0.78, 0.84), vec3<f32>(1.0), c), cov * 0.9);
            sun = sun * (1.0 - cov * 0.85);
        }
        var od: FragmentOutput;
        od.color = vec4<f32>(to_linear(col + vec3<f32>(1.0, 0.95, 0.8) * sun), 1.0);
        return od;
    }
    if (p.fog.w > 3.5) {
        if (t.a < 0.5) { discard; }
        let td = t.rgb;
        let mn = min(td.r, min(td.g, td.b));
        let mx = max(td.r, max(td.g, td.b));
        let key = smoothstep(0.80, 0.93, mn) * (1.0 - smoothstep(0.06, 0.14, mx - mn));
        if (p.up_factor.w > 0.5 && key > 0.5) { discard; }
        var hc = t.rgb * p.up_factor.xyz;
        if (p.up_factor.w > 0.5 && p.tint.w < -0.5) {
            let hz = smoothstep(0.58, 0.85, mn) * (1.0 - smoothstep(0.10, 0.22, mx - mn));
            let dir = normalize(in.world_position.xyz - view.world_position);
            let sky = mix(p.fog_col.rgb, p.tint.rgb, sqrt(clamp(dir.y, 0.0, 1.0))) + vec3<f32>(1.0, 0.95, 0.8) * pow(max(dot(dir, normalize(p.light_dir.xyz)), 0.0), 200.0);
            hc = mix(hc, sky, hz);
        }
        var oh: FragmentOutput;
        oh.color = vec4<f32>(to_linear(hc), 1.0);
        return oh;
    }
    if (view.viewport.z > 2049.5 && view.viewport.z < 2050.5) {
        let v = clamp((1.0 - in.position.z) * 65535.0, 0.0, 65535.0);
        let hi = floor(v / 256.0);
        let lo = floor(v - hi * 256.0);
        var os: FragmentOutput;
        os.color = vec4<f32>(to_linear(vec3<f32>(hi / 255.0, lo / 255.0, 0.0)), 1.0);
        return os;
    }
    var base = t.rgb;
    @if(VERTEX_COLORS) { base = base * in.color.rgb; }
    if (p.tint.w > 0.5) {
        let l = dot(base, vec3<f32>(0.299, 0.587, 0.114));
        base = p.tint.rgb * clamp(0.78 + 0.45 * l, 0.78, 1.0);
    }
    var macro_t = vec3<f32>(1.0);
    if (p.misc.z > 0.5) {
        @if(TEX_ARRAY) { macro_t = textureSample(tex, tex_sampler, in.uv * 0.07, i32(round(in.uv_b.x))).rgb; }
        @if(!TEX_ARRAY) { macro_t = textureSample(tex, tex_sampler, in.uv * 0.07).rgb; }
    }
    if (p.misc.z > 0.5 && max(abs(in.uv.x), abs(in.uv.y)) > 3.0) { base = base * mix(vec3<f32>(1.0), macro_t * 1.7, 0.45); }
    var n = normalize(in.world_normal);
    if (!is_front) { n = -n; }
    var diff = max(dot(n, p.light_dir.xyz), 0.0);
    if (p.shadow.x > 0.5 && p.fog.w < 0.5) { diff = diff * shadow_lit(in.world_position.xyz, n); }
    var c: vec3<f32>;
    if (p.fog.w < 0.5) {
        let grd = vec3<f32>(0.34, 0.36, 0.26);
        let amb = mix(grd, p.amb_sky.rgb, 0.5 + 0.5 * n.y) * 0.46;
        c = pow(max(base * (amb + 0.5 * p.misc.w + diff * 1.15 * p.sun_col.rgb) * p.misc.x, vec3<f32>(0.0)), vec3<f32>(0.94));
        if (p.shadow.x > 0.5) { c = c * (1.0 - contact_occ(in.world_position.xyz, n)); }
        c = c + p.misc.w * vec3<f32>(0.13, 0.135, 0.125);
        if (p.up_factor.x > 0.0 && diff > 0.01) {
            let v = normalize(view.world_position - in.world_position.xyz);
            let hv = normalize(p.light_dir.xyz + v);
            c = c + pow(max(dot(n, hv), 0.0), 28.0) * p.up_factor.x * vec3<f32>(1.0, 0.97, 0.9);
        }
    } else if (p.fog.w < 1.5) {
        c = base * (select(0.88, p.misc.x, p.misc.w > 0.0) + select(0.22, p.misc.w, p.misc.w > 0.0) * diff);
        if (p.shadow.x > 0.5) { c = c * (1.0 - contact_occ(in.world_position.xyz, n)); }
    } else {
        c = base;
    }
    if (p.fog.w < 1.5) { c = mix(vec3<f32>(dot(c, vec3<f32>(0.299, 0.587, 0.114))), c, p.light_dir.w); }
    let d = length(in.world_position.xyz - view.world_position);
    let fg = clamp((d - p.fog.x) / (p.fog.y - p.fog.x), 0.0, 1.0);
    c = mix(c, p.fog_col.rgb, fg * fg);
    c = c * vec3<f32>(0.955, 1.0, 1.05);
    var out: FragmentOutput;
    let oa = t.a * p.fog.z;
    out.color = vec4<f32>(to_linear(c), select(oa, oa * oa, p.up_factor.y > 0.5));
    return out;
}
