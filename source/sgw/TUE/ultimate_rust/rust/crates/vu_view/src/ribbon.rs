// SPDX-License-Identifier: MPL-2.0

use crate::input::Human;
use crate::sim::{gd, Sim};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use vu_gd::Vec3 as GV3;
use vu_sim::match_::Match;
use vu_sim::throw_bundle as tb;
use vu_sim::var::Var;

pub const TTB_N: i64 = 48;
pub const TTB_BUDGET_MS: f64 = 3.0;
pub const TTB_KEYS_SHOW: f64 = 1.5;
pub const RIBBON_W: f64 = 0.14;
const RIBBON_COLOUR: [f32; 4] = [0.25, 0.55, 1.0, 0.75];
const OOB_COLOUR: [f32; 4] = [1.0, 0.2, 0.15, 0.85];
const TTB_NOW: [f32; 4] = [1.0, 0.92, 0.35, 0.95];
const TTB_NOW_RIBBON: [f32; 4] = [0.55, 1.0, 1.0, 0.9];

#[derive(Resource)]
pub struct RibbonState {
    pub previews_drawn: i64,
    pub ttb_drawn: i64,
    pub ttb_verts: usize,
    pub ttb_shown: (String, f64),
    pub ttb_keys_show: (String, f64),
    pub ttb_keys_left: f64,
    scheme_saved: String,
    pub work_max_ms: f64,
    rounds_seen: i64,
    frames: u64,
}

impl Default for RibbonState {
    fn default() -> Self {
        RibbonState {
            previews_drawn: -1,
            ttb_drawn: -1,
            ttb_verts: 0,
            ttb_shown: (String::new(), 0.0),
            ttb_keys_show: (String::new(), 0.0),
            ttb_keys_left: 0.0,
            scheme_saved: String::new(),
            work_max_ms: 0.0,
            rounds_seen: 0,
            frames: 0,
        }
    }
}

#[derive(Resource)]
struct Handles {
    ribbon: Entity,
    ribbon_mesh: Handle<Mesh>,
    ribbon_mat: Handle<StandardMaterial>,
    end: Entity,
    end_mat: Handle<StandardMaterial>,
    ttb: Entity,
    ttb_mesh: Handle<Mesh>,
}

pub struct RibbonPlugin;

impl Plugin for RibbonPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RibbonState>().add_systems(Startup, spawn).add_systems(Update, (ttb_view_sys, draw_sys).chain());
    }
}

fn lin(c: [f32; 4]) -> Color {
    Color::srgba(c[0], c[1], c[2], c[3])
}

fn mat(c: [f32; 4]) -> StandardMaterial {
    StandardMaterial { base_color: lin(c), unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, fog_enabled: false, ..default() }
}

fn empty_mesh() -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, Vec::<[f32; 3]>::new())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, Vec::<[f32; 3]>::new())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, Vec::<[f32; 2]>::new())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, Vec::<[f32; 4]>::new())
        .with_inserted_indices(Indices::U32(vec![]))
}

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let ribbon_mesh = meshes.add(empty_mesh());
    let ribbon_mat = mats.add(mat(RIBBON_COLOUR));
    let end_mat = mats.add(mat(RIBBON_COLOUR));
    let ttb_mesh = meshes.add(empty_mesh());
    let ttb_mat = mats.add(StandardMaterial { base_color: Color::WHITE, ..mat([1.0, 1.0, 1.0, 1.0]) });
    let ribbon = commands
        .spawn((Mesh3d(ribbon_mesh.clone()), MeshMaterial3d(ribbon_mat.clone()), Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster, crate::headset::Overlay("flight ribbon")))
        .id();
    let end = commands
        .spawn((
            Mesh3d(meshes.add(Torus::new(0.45, 0.6))),
            MeshMaterial3d(end_mat.clone()),
            crate::headset::Overlay("flight landing ring"),
            Transform::from_scale(Vec3::new(1.0, 0.15, 1.0)),
            Visibility::Hidden,
            NotShadowCaster,
        ))
        .id();
    let ttb = commands
        .spawn((Mesh3d(ttb_mesh.clone()), MeshMaterial3d(ttb_mat), Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster, crate::headset::Overlay("throw-bundle bands")))
        .id();
    commands.insert_resource(Handles { ribbon, ribbon_mesh, ribbon_mat, end, end_mat, ttb, ttb_mesh });
}

fn ttb_quad(tris: &mut Vec<GV3>, cols: &mut Vec<[f32; 4]>, a0: GV3, b0: GV3, a1: GV3, b1: GV3, c: [f32; 4]) {
    for v in [a0, b0, a1, a1, b0, b1] {
        tris.push(v);
        cols.push(c);
    }
}

pub fn ttb_ribbon(tris: &mut Vec<GV3>, cols: &mut Vec<[f32; 4]>, path: &[GV3], half: f64, c: [f32; 4]) {
    let mut prev_l = GV3::ZERO;
    let mut prev_r = GV3::ZERO;
    for i in 0..path.len() {
        let a = path[i.saturating_sub(1)];
        let b = path[(i + 1).min(path.len() - 1)];
        let along = GV3::new(b.x as f64 - a.x as f64, 0.0, b.z as f64 - a.z as f64);
        let side = if along.length() > 1e-4 { along.cross(GV3::UP).normalized() * half } else { GV3::RIGHT * half };
        let l = path[i] - side;
        let rr = path[i] + side;
        if i > 0 {
            ttb_quad(tris, cols, prev_l, prev_r, l, rr, c);
        }
        prev_l = l;
        prev_r = rr;
    }
}

pub fn ttb_ribbon_path(m: &Match, id: &str, s: f64) -> Vec<GV3> {
    let rows = tb::rows();
    let mut i: i64 = -1;
    for j in 0..rows.len() as i64 {
        if &*rows.at(j).dict().at("id").s() == id {
            i = j;
        }
    }
    if i < 0 || i >= m.ttb_rows.len() as i64 {
        return Vec::new();
    }
    let r = rows.at(i).dict();
    let paths = m.ttb_rows.at(i).dict().at("paths").arr();
    let get = |k: i64| -> Vec<GV3> {
        match paths.at(k) {
            Var::PV3(v) => (*v).clone(),
            _ => Vec::new(),
        }
    };
    if !tb::is_band(&r) {
        let p0 = get(0);
        return if p0.len() >= 2 { tb::resample(&p0, TTB_N) } else { Vec::new() };
    }
    let x = vu_gd::clampf(s, 0.0, 1.0) * tb::SLICES as f64;
    let mut k = (x as i64).min(tb::SLICES - 1);
    let mut f = x - k as f64;
    if id == "floater" && s >= tb::SAMPLES[(tb::SLICES - 1) as usize] {
        k = tb::SLICES - 1;
        f = if s >= crate::pad::CLOUD_RT { 1.0 } else { 0.0 };
    }
    let pa = get(k);
    let pb = get(k + 1);
    if pa.len() < 2 || pb.len() < 2 {
        let one = if pa.len() >= 2 { pa } else { pb };
        return if one.len() >= 2 { tb::resample(&one, TTB_N) } else { Vec::new() };
    }
    let a = tb::resample(&pa, TTB_N);
    let b = tb::resample(&pb, TTB_N);
    (0..TTB_N as usize).map(|j| a[j].lerp(b[j], f)).collect()
}

pub fn ttb_device_of(h: &Human) -> &'static str {
    if h.keyboard && h.hint_kind().has_keyboard() {
        "kbd"
    } else if h.pad_device() >= 0 || h.keyboard {
        "pad"
    } else {
        "keys"
    }
}

pub fn ttb_view(st: &mut RibbonState, h: &mut Human, m: &mut Match, dt: f64) {
    if m.ttb {
        m.ttb_device = ttb_device_of(h).to_string();
        if m.ttb_device == "kbd" && m.ttb_fakes.is_empty() {
            m.ttb_fakes = crate::variety::FAKES.iter().map(|f| (f.0.to_string(), false)).collect();
        }
        if h.pad.scheme == "simple" {
            st.scheme_saved = "simple".into();
            h.pad.scheme = "full".into();
        }
        let t0 = std::time::Instant::now();
        m.ttb_work_budgeted(dt, TTB_BUDGET_MS);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        st.work_max_ms = st.work_max_ms.max(ms);
        if std::env::var("VU_TTB_LOG").is_ok() && (ms > 1.0 || m.ttb_rounds != st.rounds_seen) {
            eprintln!("vu_view: ttb_work {ms:.1} ms (todo {}, rounds {}, changes {})", m.ttb_todo.len(), m.ttb_rounds, m.ttb_changes);
        }
        st.rounds_seen = m.ttb_rounds;
        st.frames += 1;
        if std::env::var("VU_TTB_LOG").is_ok() && st.frames % 600 == 0 {
            let solved = m.ttb_rows.items().iter().map(|r| r.dict().at("paths").arr().items().iter().filter(|p| matches!(p, Var::PV3(v) if v.len() >= 2)).count()).sum::<usize>();
            eprintln!("vu_view: ttb frame {} todo {} solved paths {} rounds {} tries {} shown {:?} verts {}", st.frames, m.ttb_todo.len(), solved, m.ttb_rounds, m.ttb_tries, st.ttb_shown, st.ttb_verts);
        }
        let mut show = if !h.pad.paused { h.pad.ttb_now() } else { (String::new(), 0.0) };
        st.ttb_keys_left -= dt;
        if show.0.is_empty() && st.ttb_keys_left > 0.0 {
            show = st.ttb_keys_show.clone();
        }
        if show.0 != st.ttb_shown.0 || (show.1 - st.ttb_shown.1).abs() > 0.004 {
            st.ttb_shown = show;
            st.ttb_drawn = -1;
        }
    } else if !st.scheme_saved.is_empty() {
        h.pad.scheme = std::mem::take(&mut st.scheme_saved);
    }
}

fn ttb_view_sys(mut st: ResMut<RibbonState>, h: Option<ResMut<Human>>, mut sim: NonSendMut<Sim>, time: Res<Time<Real>>) {
    let Some(mut h) = h else { return };
    if let Some(k) = h.ttb_keys.take() {
        st.ttb_keys_show = k;
        st.ttb_keys_left = TTB_KEYS_SHOW;
    }
    ttb_view(&mut st, &mut h, &mut sim.m, time.delta_secs_f64());
}

fn fill(meshes: &mut Assets<Mesh>, h: &Handle<Mesh>, pos: &[GV3], col: Option<&[[f32; 4]]>, idx: Vec<u32>) {
    let Some(mut m) = meshes.get_mut(h) else { return };
    let p: Vec<[f32; 3]> = pos.iter().map(|v| [v.x, v.y, v.z]).collect();
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; p.len()]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 0.0]; p.len()]);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col.map(|c| c.to_vec()).unwrap_or_else(|| vec![[1.0f32; 4]; p.len()]));
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
    m.insert_indices(Indices::U32(idx));
}

#[allow(clippy::too_many_arguments)]
fn draw_sys(
    mut st: ResMut<RibbonState>,
    sim: NonSend<Sim>,
    hud: Option<Res<crate::play_hud::PlayHud>>,
    hd: Option<Res<Handles>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut vis: Query<(&mut Visibility, &mut Transform)>,
) {
    let Some(hd) = hd else { return };
    let m = &sim.m;
    let oob = hud.as_ref().is_some_and(|h| h.oob_warn);
    let rc = if m.ttb { TTB_NOW } else if oob { OOB_COLOUR } else { RIBBON_COLOUR };
    for mh in [&hd.ribbon_mat, &hd.end_mat] {
        if let Some(mut x) = mats.get_mut(mh) {
            x.base_color = lin(rc);
        }
    }
    if m.previews != st.previews_drawn {
        st.previews_drawn = m.previews;
        let path = &m.preview_path;
        let shown = path.len() >= 2;
        if let Ok((mut v, _)) = vis.get_mut(hd.ribbon) {
            *v = if shown { Visibility::Inherited } else { Visibility::Hidden };
        }
        if let Ok((mut v, mut t)) = vis.get_mut(hd.end) {
            *v = if shown { Visibility::Inherited } else { Visibility::Hidden };
            if shown {
                let last = path[path.len() - 1];
                t.translation = Vec3::new(last.x, 0.05, last.z);
            }
        }
        if shown {
            let half = RIBBON_W * 0.5;
            let mut pos = Vec::new();
            for i in 0..path.len() {
                let a = path[i.saturating_sub(1)];
                let b = path[(i + 1).min(path.len() - 1)];
                let along = GV3::new(b.x as f64 - a.x as f64, 0.0, b.z as f64 - a.z as f64);
                let side = if along.length() > 1e-4 { along.cross(GV3::UP).normalized() * half } else { GV3::RIGHT * half };
                pos.push(path[i] - side);
                pos.push(path[i] + side);
            }
            let mut idx = Vec::new();
            for i in 0..(path.len() as u32 - 1) {
                let q = 2 * i;
                idx.extend([q, q + 1, q + 2, q + 1, q + 3, q + 2]);
            }
            fill(&mut meshes, &hd.ribbon_mesh, &pos, None, idx);
        }
    }
    let ttb_visible = vis.get(hd.ttb).map(|(v, _)| *v != Visibility::Hidden).unwrap_or(false);
    if m.ttb_changes != st.ttb_drawn || (!m.ttb && ttb_visible) {
        st.ttb_drawn = m.ttb_changes;
        let show = m.ttb && m.ttb_rows.len() > 0;
        let mut tris = Vec::new();
        let mut cols = Vec::new();
        if show {
            let path = ttb_ribbon_path(m, &st.ttb_shown.0, st.ttb_shown.1);
            if path.len() >= 2 {
                ttb_ribbon(&mut tris, &mut cols, &path, RIBBON_W, TTB_NOW_RIBBON);
            }
        }
        st.ttb_verts = tris.len();
        if std::env::var("VU_TTB_LOG").is_ok() {
            eprintln!("vu_view: ttb draw {:?} verts {} first {:?}", st.ttb_shown, tris.len(), tris.first());
        }
        if let Ok((mut v, _)) = vis.get_mut(hd.ttb) {
            *v = if show && !tris.is_empty() { Visibility::Inherited } else { Visibility::Hidden };
        }
        if !tris.is_empty() {
            let idx = (0..tris.len() as u32).collect();
            fill(&mut meshes, &hd.ttb_mesh, &tris, Some(&cols), idx);
        }
    }
    let _ = gd;
}
