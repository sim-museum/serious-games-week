// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use bevy::diagnostic::DiagnosticsStore;
use bevy::prelude::*;
use std::collections::BTreeMap;

pub fn fit(win: Vec2, pic: (u32, u32)) -> Vec2 {
    let (pw, ph) = (pic.0.max(1) as f32, pic.1.max(1) as f32);
    let s = (win.x / pw).min(win.y / ph);
    Vec2::new(pw * s, ph * s)
}

fn env_samples(var: &str) -> Option<Msaa> {
    match std::env::var(var).ok()?.trim() {
        "0" | "1" | "off" => Some(Msaa::Off),
        "2" => Some(Msaa::Sample2),
        "4" => Some(Msaa::Sample4),
        "8" => Some(Msaa::Sample8),
        _ => None,
    }
}

pub const WIDE: f32 = 16.0 / 9.0;
pub fn julia_narrow() -> bool { static J: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *J.get_or_init(|| std::env::var("RV_NARROW_JULIA").is_ok_and(|v| v == "1")) }
pub fn view_fov_y(fov_y: f32, aspect: f32) -> f32 { view_fov_y_ref(fov_y, aspect, WIDE) }
pub fn view_fov_y_ref(fov_y: f32, aspect: f32, wide: f32) -> f32 {
    if julia_narrow() || aspect <= 0.0 || aspect >= wide - 1e-3 { return fov_y; }
    2.0 * ((fov_y / 2.0).tan() * wide / aspect).atan()
}

pub fn view_msaa() -> Option<Msaa> { env_samples("RV_MSAA") }

pub const DEFAULT_MSAA: u32 = 4;

pub fn parse_msaa(v: &str) -> Option<u32> {
    match v.trim() { "0" | "1" | "off" => Some(1), "2" => Some(2), "4" => Some(4), "8" => Some(8), _ => None }
}

pub fn samples_for(want: u32, ok: impl Fn(u32) -> bool) -> (Msaa, Option<String>) {
    let want = match want { 0 | 1 => 1, 2 | 3 => 2, 4..=7 => 4, _ => 8 };
    let got = [8u32, 4, 2, 1].into_iter().filter(|n| *n <= want).find(|n| *n == 1 || ok(*n)).unwrap_or(1);
    let name = |n: u32| if n == 1 { "off".to_string() } else { format!("{n}x") };
    let note = (got != want).then(|| format!("racer_view: anti-aliasing {} is not supported by this GPU for the picture; using {}", name(want), name(got)));
    (Msaa::from_samples(got), note)
}

pub fn gpu_sample_counts(adapter: &bevy::render::renderer::RenderAdapter, device: &bevy::render::renderer::RenderDevice, hdr: bool) -> Vec<u32> {
    use bevy::render::render_resource::TextureFormat as F;
    let feats = device.features();
    let specific = feats.contains(bevy::render::settings::WgpuFeatures::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES);
    let colour = if hdr { F::Rgba16Float } else { F::Rgba8UnormSrgb };
    let flags: Vec<_> = [colour, F::Depth32Float].iter().map(|f| if specific { adapter.get_texture_format_features(*f).flags } else { f.guaranteed_format_features(feats).flags }).collect();
    [1u32, 2, 4, 8].into_iter().filter(|n| flags.iter().all(|fl| fl.sample_count_supported(*n))).collect()
}
pub fn hdr_off() -> bool { std::env::var("RV_HDR").is_ok_and(|v| v == "0") }
pub fn window_msaa() -> Option<Msaa> { env_samples("RV_WIN_MSAA") }
pub fn hud_no_writeback() -> bool { std::env::var("RV_HUD_WB").is_ok_and(|v| v == "0") }
pub fn no_vsync() -> bool { std::env::var("RV_NOVSYNC").is_ok_and(|v| v == "1") }

#[derive(Resource)]
pub struct GpuDiag { warm: u32, n: u32, frame: u32, seen: Option<std::time::Instant>, batches: u32, acc: BTreeMap<String, f64>, wall: Vec<f32>, shot: Option<(std::path::PathBuf, u32)> }

impl GpuDiag {
    pub fn from_env() -> Option<GpuDiag> {
        let v = std::env::var("RV_GPU_DIAG").ok()?;
        let (w, n) = v.split_once(',')?;
        Some(GpuDiag { warm: w.trim().parse().ok()?, n: n.trim().parse().ok()?, frame: 0, seen: None, batches: 0, acc: BTreeMap::new(), wall: Vec::new(), shot: None })
    }
}

pub fn gpu_diag(mut st: ResMut<GpuDiag>, store: Res<DiagnosticsStore>, real: Res<Time<Real>>, windows: Query<&Window>, images: Res<Assets<Image>>, meshes: Res<Assets<Mesh>>, mut commands: Commands, mut exit: MessageWriter<AppExit>) {
    st.frame += 1;
    let (warm, n, frame) = (st.warm, st.n, st.frame);
    let mut newest: Option<std::time::Instant> = st.seen;
    let mut batch: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for d in store.iter() {
        let p = d.path().as_str();
        if !p.ends_with("elapsed_gpu") { continue; }
        for m in d.measurements() {
            let t: std::time::Instant = m.time.into();
            if st.seen.is_some_and(|s| t <= s) { continue; }
            if newest.is_none_or(|x| t > x) { newest = Some(t); }
            batch.entry(p.trim_start_matches("render/").trim_end_matches("/elapsed_gpu").to_string()).or_default().push(m.value);
        }
    }
    st.seen = newest;
    if frame > warm && frame <= warm + n {
        st.wall.push(real.delta_secs() * 1000.0);
        if !batch.is_empty() {
            st.batches += 1;
            for (k, vs) in batch { for (i, v) in vs.iter().enumerate() { *st.acc.entry(format!("{k}#{i}")).or_default() += v; } }
        }
    }
    if frame == warm + n {
        let b = st.batches.max(1) as f64;
        let mut total = 0.0;
        let keys: Vec<String> = st.acc.keys().cloned().collect();
        for (k, v) in &st.acc {
            let base = k.split('#').next().unwrap_or(k);
            let leaf = !keys.iter().any(|o| o != k && o.starts_with(&format!("{base}/")));
            if leaf { total += v / b; }
            eprintln!("racer: gpu {k:<48} {:7.3} ms{}", v / b, if leaf { "" } else { "  (holds the ones below)" });
        }
        let mut w = st.wall.clone(); w.sort_by(|a, b| a.total_cmp(b));
        let med = w.get(w.len() / 2).copied().unwrap_or(0.0);
        let win = windows.iter().next().map(|w| (w.physical_width(), w.physical_height())).unwrap_or((0, 0));
        eprintln!("racer: gpu total {total:.3} ms over {} timed frames of {}; wall frame time median {med:.1} ms; window {}x{}", st.batches, n, win.0, win.1);
        let (mut ib, mut ni, mut big) = (0u64, 0u32, Vec::new());
        for (_, im) in images.iter() {
            let d = &im.texture_descriptor;
            let bpp = d.format.block_copy_size(None).unwrap_or(4) as u64;
            let (mut w, mut h, mut b) = (d.size.width as u64, d.size.height as u64, 0u64);
            for _ in 0..d.mip_level_count.max(1) { b += w * h * bpp; w = (w / 2).max(1); h = (h / 2).max(1); }
            b *= d.size.depth_or_array_layers.max(1) as u64;
            ib += b; ni += 1;
            big.push((b, format!("{}x{}x{} {:?}", d.size.width, d.size.height, d.size.depth_or_array_layers, d.format)));
        }
        big.sort_by(|a, b| b.0.cmp(&a.0));
        let (mut mb, mut nm) = (0u64, 0u32);
        for (_, m) in meshes.iter() {
            mb += m.get_vertex_size() * m.count_vertices() as u64 + m.indices().map_or(0, |i| i.len() as u64 * 4);
            nm += 1;
        }
        eprintln!("racer: gpu memory: {ni} pictures {:.1} MB (largest {}), {nm} meshes {:.1} MB", ib as f64 / 1e6,
            big.iter().take(4).map(|(b, s)| format!("{s} {:.1} MB", *b as f64 / 1e6)).collect::<Vec<_>>().join(", "), mb as f64 / 1e6);
        for p in ["mesh_allocator_slabs", "mesh_allocator_slabs_size", "mesh_allocator_allocations"] {
            if let Some(v) = store.get(&bevy::diagnostic::DiagnosticPath::new(p)).and_then(|d| d.value()) { eprintln!("racer: gpu {p} {v:.0}"); }
        }
        match std::env::var_os("RACER_WINDOW_SHOT").filter(|p| !p.is_empty()) {
            Some(p) => {
                let p = std::path::PathBuf::from(p);
                let _ = std::fs::remove_file(&p);
                commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window()).observe(bevy::render::view::screenshot::save_to_disk(p.clone()));
                st.shot = Some((p, frame));
            }
            None => { exit.write(AppExit::Success); }
        }
    }
    if let Some((p, f0)) = &st.shot {
        if p.is_file() || frame > f0 + 30 { eprintln!("racer: gpu diag window shot {} ({} frames after)", p.display(), frame - f0); exit.write(AppExit::Success); }
    }
}

