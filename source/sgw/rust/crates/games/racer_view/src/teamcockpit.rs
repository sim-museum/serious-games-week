// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::interior::Interior;
use crate::meshbuild::{extract, Opts, Part};
use bevy::math::{Quat, Vec3};
use racer_data::parse3do::{parse_3do, EnvOpts, ParseOpts};
use std::path::Path;

pub const TEAM_CUFF_INTO: f32 = 0.03;
pub const MIRMOUNT_RADII: f32 = 10.0;
pub const MIRSTALK_RADII: f32 = 4.0;
pub const HEAD_BOX: [f32; 5] = [0.16, 0.10, 0.16, 0.30, 0.16];
pub fn in_head(tr: &[[f32; 3]], e: Vec3) -> bool {
    let inb = |v: Vec3, g: f32| v.z.abs() <= HEAD_BOX[0] + g && v.y >= e.y - HEAD_BOX[1] - g && v.y <= e.y + HEAD_BOX[2] + g && v.x >= e.x - HEAD_BOX[3] - g && v.x <= e.x + HEAD_BOX[4] + g;
    inb((Vec3::from(tr[0]) + Vec3::from(tr[1]) + Vec3::from(tr[2])) / 3.0, 0.0) && tr.iter().all(|v| inb(Vec3::from(*v), 0.08))
}

pub struct Team {
    pub view: crate::camera::Viewpoint, pub interior: Interior, pub textures: crate::folder::Folder, pub name: String,
    pub seat: Vec3,
    pub grade: (f32, f32),
    pub arm_grade: Option<(f32, f32)>,
    pub flat: Option<(f32, f32)>,
    pub set55: bool,
    pub screens: Vec<Part>, pub screen_alpha: f32, pub screen_fill: f32,
    pub visor: Vec<Part>,
    pub glassy: Vec<Part>,
    pub maxlat: f32,
    pub shift: (f32, f32) }

pub const TEAM_WIN_ALPHA: f32 = 0.3;
pub const TEAM_WIN_ALPHA55: f32 = 1.0;
pub const TEAM_WIN_AMB55: f32 = 0.0;
pub const VISOR_ALPHA: f32 = 0.08;
fn screens_off() -> bool { std::env::var_os("RV_SCREENS_OFF").is_some_and(|v| v != "0") }

pub struct Set55<'a> { pub fold: &'a str, pub chassis_off: [f32; 2] }
pub fn eye55(fold: &str) -> (f32, f32) {
    match fold { "c07" => (-0.43, 0.021), "murasama" => (-0.08, -0.028), "eagle" => (0.18, 0.0), "brm" => (0.07, 0.07), "c08" => (0.17, 0.034), "coventry" => (0.14, 0.012), "brabham" => (0.0, -0.044), _ => (0.0, 0.0) }
}
pub fn eye55_raise(fold: &str) -> f32 {
    if std::env::var_os("RV_EYE55_JULIA").is_some() { return 0.0; }
    match fold { "brm" => 0.023, "c07" => 0.034, "c08" => 0.006, _ => 0.0 }
}
pub fn eye55_pitch(fold: &str) -> f32 {
    if std::env::var_os("RV_EYE55_JULIA").is_some() { return 0.0; }
    match fold { "brm" | "c07" | "c08" => 0.0, _ => 0.0 }
}
pub fn viewpoint(car: &str) -> crate::camera::Viewpoint {
    use crate::camera::Viewpoint;
    if std::env::var_os("RV_VIEWPOINT_JULIA").is_some() { return Viewpoint::julia(eye55_pitch(car)); }
    let (x, y, pitch) = match car {
        "Lotus" => (0.140, 0.393, 2.92),
        "Ferrari" => (0.174, 0.435, 6.58),
        "BRM" => (0.170, 0.400, 3.66),
        "Eagle" => (0.119, 0.361, -0.25),
        "Brabham" => (0.181, 0.424, 6.36),
        "55/brabham" => (0.161, 0.414, 4.62),
        "55/brm" => (0.077, 0.395, 4.04),
        "55/coventry" => (0.204, 0.409, 4.20),
        "55/eagle" => (0.215, 0.403, 4.15),
        "55/ferrari" => (0.129, 0.401, 4.06),
        "55/lotus" => (0.099, 0.399, 3.83),
        "55/murasama" => (0.135, 0.393, 3.24),
        "55/c07" => (0.074, 0.382, 3.49),
        "55/c08" => (0.204, 0.419, 5.63),
        _ => (0.157, 0.403, 3.85),
    };
    Viewpoint { eye: Vec3::new(x, y, 0.0), pitch, fov_y: crate::camera::classic_fov_y() }
}
pub fn seat67(key: &str) -> Vec3 {
    if std::env::var_os("RV_VIEWPOINT_JULIA").is_some() { return Vec3::ZERO; }
    if let Some(v) = std::env::var("RV_SEAT67").ok().map(|s| s.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect::<Vec<_>>()).filter(|v| v.len() == 2) { return Vec3::new(v[0], v[1], 0.0); }
    match key { "Ferrari" => Vec3::new(0.124, 0.057, 0.0), _ => Vec3::ZERO }
}
pub fn grade_for(set55: bool) -> (f32, f32) {
    if set55 {
        if let Some(v) = std::env::var("RV_GRADE55").ok().map(|v| v.split(',').filter_map(|x| x.parse::<f32>().ok()).collect::<Vec<_>>()).filter(|v| v.len() == 2) { return (v[0], v[1]); }
        if std::env::var_os("RV_GRADE55_JULIA").is_none() { return (1.0, 0.62); }
    }
    (1.2, 0.78)
}
pub fn maxlat55(fold: &str) -> f32 {
    if let Some(v) = std::env::var("RV_MAXLAT55").ok().and_then(|v| v.split_once(':').filter(|(f, _)| *f == fold).and_then(|(_, m)| m.parse::<f32>().ok())) { return v; }
    match fold { "lotus" => 0.82, "c07" => 0.85, "c08" if std::env::var_os("RV_MAXLAT_C08_JULIA").is_none() => 0.85, _ => 0.30 }
}
pub fn extscreen55(fold: &str) -> &'static [&'static str] { match fold { "murasama" => &["mowmain2"], "brm" => &["t16main2"], "lotus" => &["d50main2"], "ferrari" => &["fermain2"], _ => &[] } }
pub fn maxlat_tex55(fold: &str) -> Option<(f32, [&'static str; 2], Option<(f32, f32)>)> {
    match fold { "brm" => Some((0.40, ["t16cpit", "t16dash"], Some((-0.05, 0.42)))), "eagle" => Some((0.40, ["mascpit", "masdash"], None)), _ => None }
}
pub fn archcut55(fold: &str) -> Vec<(&'static str, f32, f32, f32, f32, f32)> {
    match fold {
        "c07" => vec![("c07d", -0.60, -0.02, 0.30, 0.57, 0.37), ("c07d", -0.02, 0.80, 0.33, 0.405, 0.37)],
        "brabham" => vec![("v55cpit", -0.50, -0.15, 0.40, 9.0, 9.0), ("brad", -0.45, -0.12, 0.445, 9.0, 9.0)],
        "brm" => vec![("t16main2", -0.05, 0.15, -9.0, 0.45, 9.0)],
        _ => vec![],
    }
}
pub fn dashcut55(fold: &str) -> Option<(&'static str, f32)> { match fold { "brabham" => Some(("v55dash", -0.30)), "c07" => Some(("mstdash", -0.20)), _ => None } }
pub fn is_wheel55(t: &str) -> bool { matches!(t.to_lowercase().as_str(), "vteerh2" | "bteerh2" | "steerh2" | "8teerh2" | "eteerh2" | "fteerh2" | "lteerh2" | "lsterlo" | "mteerh2") }
pub fn is_wheel55_lo(t: &str) -> bool { matches!(t.to_lowercase().as_str(), "vteerl2" | "bteerl2" | "steerl2" | "8teerl2" | "eteerl2" | "fteerl2" | "lteerl2" | "mteerl2") }
pub fn is_running_gear(t: &str) -> bool {
    let t = t.to_lowercase();
    ["drum", "susp", "axle", "frontla", "aliple", "drmbr", "shok", "shift"].iter().any(|k| t.contains(k)) && true
        || t == "lfront" || t.trim_end_matches(|c: char| c.is_ascii_digit()).ends_with("farm") || t == "larm2"
}

pub fn is_hand(t: &str) -> bool {
    let t = t.to_lowercase();
    if t.starts_with("hand") || t.ends_with("hand") || t.ends_with("hnd") { return true; }
    let b = t.as_bytes();
    b.len() >= 4 && b[b.len() - 1].is_ascii_digit() && &t[t.len() - 3..t.len() - 1] == "hn"
}
pub fn is_arm(t: &str) -> bool {
    let t = t.to_lowercase();
    if t == "arms" { return false; }
    let s = t.trim_end_matches(|c: char| c.is_ascii_digit());
    s.ends_with("arms") || s.ends_with("arm")
}
pub fn half_clear(p: &Part, t: &racer_data::mip::Rgba) -> bool { let (n, _, mid) = alpha_shares(p, t); n > 0 && 2 * mid > n }
pub fn clear_share(p: &Part, t: &racer_data::mip::Rgba) -> f32 { let (n, clear, _) = alpha_shares(p, t); if n == 0 { 0.0 } else { clear as f32 / n as f32 } }
fn alpha_shares(p: &Part, t: &racer_data::mip::Rgba) -> (usize, usize, usize) {
    let (mut n, mut clear, mut mid) = (0usize, 0usize, 0usize);
    if t.w == 0 || t.h == 0 { return (0, 0, 0); }
    for tri in p.uv.chunks_exact(3) {
        for i in 0..=4 { for j in 0..=(4 - i) {
            let (a, b) = (i as f32 / 4.0, j as f32 / 4.0);
            let (u, v) = (tri[0][0] * (1.0 - a - b) + tri[1][0] * a + tri[2][0] * b, tri[0][1] * (1.0 - a - b) + tri[1][1] * a + tri[2][1] * b);
            let (x, y) = ((u.rem_euclid(1.0) * t.w as f32) as u32 % t.w, (v.rem_euclid(1.0) * t.h as f32) as u32 % t.h);
            let al = t.px[(4 * (y * t.w + x) + 3) as usize];
            n += 1;
            if al < 40 { clear += 1; } else if al < 215 { mid += 1; }
        } }
    }
    (n, clear, mid)
}
pub fn noisy_glass(p: &Part, t: &racer_data::mip::Rgba) -> bool {
    let (mut n, mut sat) = (0usize, 0.0f32);
    if t.w == 0 || t.h == 0 { return false; }
    for tri in p.uv.chunks_exact(3) {
        for i in 0..=4 { for j in 0..=(4 - i) {
            let (a, b) = (i as f32 / 4.0, j as f32 / 4.0);
            let (u, v) = (tri[0][0] * (1.0 - a - b) + tri[1][0] * a + tri[2][0] * b, tri[0][1] * (1.0 - a - b) + tri[1][1] * a + tri[2][1] * b);
            let (x, y) = ((u.rem_euclid(1.0) * t.w as f32) as u32 % t.w, (v.rem_euclid(1.0) * t.h as f32) as u32 % t.h);
            let q = &t.px[(4 * (y * t.w + x)) as usize..(4 * (y * t.w + x) + 4) as usize];
            if q[3] < 40 { continue; }
            let (mx, mn) = (q[0].max(q[1]).max(q[2]) as f32, q[0].min(q[1]).min(q[2]) as f32);
            n += 1;
            sat += (mx - mn) / mx.max(1.0);
        } }
    }
    n > 0 && sat / n as f32 > 0.4
}
pub fn is_wheel(t: &str) -> bool { crate::cars::is_own_steering_wheel(t) || is_wheel55(t) }
pub fn is_win(t: &str) -> bool { let t = t.to_lowercase(); t.starts_with("wind") || t.contains("glas") || (t.ends_with("win") || t[..t.len().saturating_sub(1)].ends_with("win") && t.as_bytes().last().is_some_and(|c| c.is_ascii_digit())) }
pub fn is_skip(t: &str) -> bool {
    let t = t.to_lowercase();
    matches!(t.as_str(), "plaface" | "plahelm" | "knees" | "neck" | "front1" | "front3" | "lid" | "cid" | "rid" | "fid" | "eid" | "bid" | "hid" | "arms")
        || t.ends_with("helm") || t.ends_with("sho") || is_arm(&t) || t.ends_with("kne")
}
fn ends_any(t: &str, s: &[&str]) -> bool { s.iter().any(|x| t.ends_with(x)) }
fn is_dash_hi(t: &str) -> bool {
    let t = t.to_lowercase();
    if ends_any(&t, &["ldash", "rdash", "dshl", "dshr", "dashl", "dashr", "dashls", "dashrs"]) { return true; }
    let b = t.as_bytes();
    b.len() >= 4 && b[b.len() - 3].is_ascii_digit() && (t.ends_with("hl") || t.ends_with("hr")) && b[b.len() - 4] == b'd'
}
pub fn is_dash_tex(t: &str) -> bool { let l = t.to_lowercase(); is_dash_hi(&l) || is_dash_lo(&l) || l.contains("dash") || l.contains("dsh") }
fn is_dash_lo(t: &str) -> bool {
    let t = t.to_lowercase();
    if t.ends_with("dasha") || t.ends_with("dha") { return true; }
    if t.ends_with("dsh") && t[..t.len() - 3].chars().all(|c| c.is_ascii_digit()) { return true; }
    let b = t.as_bytes();
    t.ends_with("sh") && t.len() >= 4 && b[b.len() - 4] == b'd' && b[b.len() - 3].is_ascii_digit()
}
fn recrease_normals(ps: &mut [Part], deg: f32) {
    use std::collections::HashMap;
    let cth = deg.to_radians().cos();
    let key = |v: &[f32; 3]| ((v[0] * 1000.0).round_ties_even() as i32, (v[1] * 1000.0).round_ties_even() as i32, (v[2] * 1000.0).round_ties_even() as i32);
    let mut faces: Vec<Vec<Vec3>> = Vec::new();
    let mut at: HashMap<(i32, i32, i32), Vec<Vec3>> = HashMap::new();
    for p in ps.iter() {
        let mut fv = Vec::new();
        for t in 0..p.pos.len() / 3 {
            let a = Vec3::from(p.pos[3 * t]);
            let g = (Vec3::from(p.pos[3 * t + 1]) - a).cross(Vec3::from(p.pos[3 * t + 2]) - a);
            let l = g.length();
            if l < 1e-12 { fv.push(Vec3::ZERO); continue; }
            let mut n = g / l;
            let s = Vec3::from(p.nrm[3 * t]) + Vec3::from(p.nrm[3 * t + 1]) + Vec3::from(p.nrm[3 * t + 2]);
            if n.dot(s) < 0.0 { n = -n; }
            fv.push(n);
            for i in 0..3 { at.entry(key(&p.pos[3 * t + i])).or_default().push(n); }
        }
        faces.push(fv);
    }
    for (pi, p) in ps.iter_mut().enumerate() {
        for t in 0..p.pos.len() / 3 {
            let f = faces[pi][t];
            if f == Vec3::ZERO { continue; }
            for i in 0..3 {
                let mut s = Vec3::ZERO;
                for n in &at[&key(&p.pos[3 * t + i])] { if n.dot(f) >= cth { s += *n; } }
                let l = s.length();
                p.nrm[3 * t + i] = (if l < 1e-6 { f } else { s / l }).to_array();
            }
        }
    }
}

pub fn is_static_mirror(t: &str) -> bool {
    let t = t.to_lowercase();
    t.ends_with("ext") || (t != "mirror" && (t.contains("mir") || { let b = t.as_bytes(); t.len() >= 4 && &t[t.len() - 4..t.len() - 1] == "rte" && b[b.len() - 1].is_ascii_digit() }))
}

fn is_flat_uv(u: [f32; 2]) -> bool { ((u[0] - 0.3).abs() < 1e-3 && (u[1] - 0.42).abs() < 1e-3) || (u[0] == 0.0 && u[1] == 0.0) }
fn tris(p: &Part) -> usize { p.pos.len() / 3 }
fn keep_tris(p: &mut Part, mut f: impl FnMut(&[[f32; 3]]) -> bool) -> usize {
    let mut out = Part { tex: p.tex.clone(), ..Default::default() };
    let mut dropped = 0;
    for t in 0..tris(p) {
        let r = 3 * t..3 * t + 3;
        if f(&p.pos[r.clone()]) { for i in r { out.pos.push(p.pos[i]); out.nrm.push(p.nrm[i]); out.uv.push(p.uv[i]); out.col.push(p.col[i]); } } else { dropped += 1; }
    }
    *p = out;
    dropped
}
fn cen(v: &[[f32; 3]]) -> Vec3 { (Vec3::from(v[0]) + Vec3::from(v[1]) + Vec3::from(v[2])) / 3.0 }
fn rotate(p: &mut Part, q: Quat, about: Vec3) {
    for (v, n) in p.pos.iter_mut().zip(p.nrm.iter_mut()) { *v = (about + q * (Vec3::from(*v) - about)).to_array(); *n = (q * Vec3::from(*n)).to_array(); }
}

fn face_centre(parts: &[Part], tex: &str) -> Option<(f32, f32)> {
    let (mut sx, mut sy, mut n) = (0.0f32, 0.0f32, 0.0f32);
    let by_suffix = tex == "*face";
    for p in parts.iter().filter(|p| if by_suffix { p.tex.to_lowercase().ends_with("face") } else { p.tex.eq_ignore_ascii_case(tex) }) { for v in &p.pos { sx += v[0]; sy += v[1]; n += 1.0; } }
    (n > 0.0).then(|| (sx / n, sy / n))
}

fn open_mesh(dir: &Path, file: &str) -> Option<racer_data::parse3do::Parsed> { open_mesh_o(dir, file, &ParseOpts::default()) }
fn open_mesh_o(dir: &Path, file: &str, o: &ParseOpts) -> Option<racer_data::parse3do::Parsed> {
    let want = file.to_lowercase();
    let p = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase() == want)?;
    parse_3do(&p, o).ok()
}

pub fn team_drop(folder_tail: &str) -> &'static [&'static str] {
    match folder_tail { "c26" => &["fbody", "fdasha"], "c09" => &["bbdasha", "bdasha"], _ => &[] }
}

pub fn tach_spec(tail: &str, set55: bool) -> Option<(&'static str, (f32, f32), f32, f64, f64, f64, f64)> {
    Some(if set55 { match tail {
        "brabham" => ("v55dash", (0.3643, 0.1504), 0.075, 192.5, 39.5, 500.0, 8000.0), "brm" => ("t16dash", (0.4976, 0.1445), 0.090, 156.7, 45.0, 1000.0, 8000.0),
        "c07" => ("mstdash", (0.5000, 0.1675), 0.090, 21.4, 31.9, 0.0, 10000.0), "c08" => ("08dash", (0.3594, 0.2666), 0.065, 29.7, 37.85, 0.0, 8000.0),
        "coventry" => ("condash", (0.4868, 0.1514), 0.075, 125.9, 35.7, 500.0, 8000.0), "eagle" => ("masdash", (0.3057, 0.1689), 0.075, 227.3, 33.2, 0.0, 8000.0),
        "ferrari" => ("ferdash", (0.4990, 0.1221), 0.068, 29.7, 37.85, 0.0, 8000.0), "lotus" => ("d50dash", (0.3931, 0.0967), 0.080, 209.4, 30.0, 0.0, 10000.0),
        "murasama" => ("mowdash", (0.5000, 0.1904), 0.080, 21.4, 31.9, 0.0, 10000.0), _ => return None } } else { match tail {
        "c28" => ("300dshr", (0.041, 0.260), 0.156, -300.0, 30.0, 4500.0, 15500.0), "c26" => ("fdashl", (0.998, 0.270), 0.152, -300.0, 30.0, 3500.0, 14500.0),
        "c17" => ("115ldash", (0.986, 0.234), 0.146, 86.0, 24.0, 0.0, 16000.0), "c20" => ("sifdshl", (0.998, 0.186), 0.146, 103.0, 25.7, 0.0, 16000.0),
        "c06" => ("t1gd2hl", (0.998, 0.322), 0.185, 103.0, 25.7, 0.0, 16000.0), "c09" => ("bbdashl", (0.986, 0.205), 0.152, 110.0, 28.7, 0.0, 16000.0), _ => return None } })
}
pub fn lamp_spec(tail: &str) -> Option<(&'static str, (f32, f32), f32)> {
    Some(match tail {
        "brabham" => ("v55dash", (0.3647, 0.1812), 0.0062),
        "brm" => ("t16dash", (0.5317, 0.1802), 0.0062),
        "c07" => ("mstdash", (0.5408, 0.1963), 0.0070),
        "c08" => ("08dash", (0.3613, 0.2402), 0.0055),
        "coventry" => ("condash", (0.5371, 0.1680), 0.0072),
        "eagle" => ("masdash", (0.3062, 0.1431), 0.0072),
        "ferrari" => ("ferdash", (0.5278, 0.1392), 0.0052),
        "lotus" => ("d50dash", (0.4253, 0.1187), 0.0052),
        "murasama" => ("mowdash", (0.5362, 0.2107), 0.0070),
        _ => return None,
    })
}
type Dial = (&'static str, (f32, f32), f32, &'static str, &'static [(f64, f64)]);
pub fn dials67(tail: &str) -> Vec<Dial> {
    const WATER: &[(f64, f64)] = &[(40.0, -138.0), (60.0, -114.0), (80.0, -90.0), (100.0, -38.0), (110.0, 3.0), (120.0, 42.0), (130.0, 90.0), (140.0, 136.0)];
    const P135: &[(f64, f64)] = &[(0.0, -135.0), (60.0, 135.0)];
    const TEMPDUAL: &[(f64, f64)] = &[(30.0, -90.0), (50.0, -115.0), (70.0, -147.0), (90.0, -180.0), (110.0, -214.0), (130.0, -244.0), (150.0, -270.0)];
    match tail {
        "c28" => vec![("300dshl", (0.543, 0.289), 0.094, "oiltemp", &[(80.0, -136.0), (90.0, -79.0), (100.0, -28.0), (110.0, 0.0), (120.0, 28.0), (130.0, 79.0), (140.0, 140.0)]),
            ("300dshl", (0.750, 0.254), 0.094, "fuelpsi", P135),
            ("300dshr", (0.322, 0.254), 0.094, "water", &[(40.0, -135.0), (80.0, -77.0), (100.0, -29.0), (120.0, 29.0), (130.0, 77.0), (140.0, 135.0)]),
            ("300dshr", (0.523, 0.289), 0.094, "oilpsi", &[(0.0, -132.0), (100.0, 132.0)])],
        "c17" => vec![("115rdash", (0.295, 0.293), 0.113, "oilpsi", &[(0.0, -90.0), (20.0, -60.0), (40.0, -25.0), (60.0, 25.0), (120.0, 60.0), (160.0, 90.0)]),
            ("115rdash", (0.295, 0.293), 0.113, "water", &[(50.0, -125.0), (60.0, -150.0), (70.0, -170.0), (80.0, -180.0), (90.0, -210.0), (100.0, -255.0)])],
        "c26" => vec![("fdashl", (0.704, 0.332), 0.098, "oilpsi", &[(0.0, -90.0), (60.0, -48.0), (80.0, 0.0), (100.0, 48.0), (120.0, 90.0)]),
            ("fdashl", (0.704, 0.352), 0.098, "oiltemp", &[(40.0, -95.0), (80.0, -180.0), (120.0, -263.0)]),
            ("fdashr", (0.305, 0.350), 0.105, "water", &[(40.0, -129.0), (60.0, -102.0), (80.0, -82.0), (100.0, -12.0), (120.0, 56.0), (140.0, 129.0)]),
            ("fdashr", (0.518, 0.536), 0.088, "fuelpsi", &[(0.0, -40.0), (213.345, 38.0)])],
        "c20" => vec![("sifdshl", (0.718, 0.210), 0.090, "water", WATER), ("sifdshl", (0.738, 0.425), 0.088, "fuelpsi", P135),
            ("sifdshr", (0.283, 0.212), 0.090, "oiltemp", &[(0.0, -135.0), (120.0, 135.0)]), ("sifdshr", (0.282, 0.428), 0.090, "oilpsi", &[(10.0, -135.0), (70.0, 135.0)])],
        "c06" => vec![("t1gd2hl", (0.347, 0.348), 0.098, "water", WATER),
            ("t1gd2hl", (0.687, 0.363), 0.100, "oiltemp", &[(0.0, -90.0), (20.0, -68.0), (40.0, -20.0), (60.0, 22.0), (100.0, 66.0), (120.0, 90.0)]),
            ("t1gd2hl", (0.688, 0.384), 0.100, "oilpsi", &[(0.0, -90.0), (40.0, -138.0), (60.0, -180.0), (80.0, -225.0), (100.0, -270.0)]),
            ("t1gd2hl", (0.204, 0.555), 0.105, "fuelpsi", &[(0.0, -140.0), (20.0, -90.0), (40.0, -45.0), (60.0, 0.0), (80.0, 45.0), (100.0, 90.0), (110.0, 140.0)])],
        "c09" => vec![("bbdashl", (0.713, 0.201), 0.088, "oilpsi", &[(0.0, -90.0), (160.0, 90.0)]), ("bbdashl", (0.713, 0.221), 0.088, "oiltemp", TEMPDUAL),
            ("bbdashr", (0.241, 0.201), 0.088, "fuelpsi", &[(0.0, -90.0), (160.0, 90.0)]), ("bbdashr", (0.241, 0.221), 0.088, "water", TEMPDUAL)],
        _ => vec![],
    }
}

pub fn dials55(tail: &str) -> Vec<Dial> {
    const VEGLIA: &[(f64, f64)] = &[(30.0, -145.0), (50.0, -115.0), (70.0, -65.0), (90.0, 0.0), (100.0, 30.0), (110.0, 70.0), (120.0, 120.0)];
    const MB: &[(f64, f64)] = &[(40.0, -135.0), (60.0, -100.0), (80.0, -50.0), (100.0, 10.0), (110.0, 70.0), (120.0, 130.0)];
    match tail {
        "brabham" => vec![("v55dash", (0.615, 0.152), 0.060, "water_f", &[(50.0, -150.0), (60.0, -135.0), (80.0, -110.0), (100.0, -80.0), (120.0, -45.0), (140.0, -15.0), (160.0, 15.0), (180.0, 45.0), (200.0, 80.0), (220.0, 110.0), (250.0, 150.0)]),
            ("v55dash", (0.691, 0.293), 0.033, "oil_f", &[(90.0, -152.0), (140.0, -111.0), (160.0, -84.0), (180.0, -42.0), (200.0, 6.0), (220.0, 56.0), (250.0, 156.0)])],
        "brm" => vec![("t16dash", (0.674, 0.110), 0.040, "water", &[(30.0, -62.0), (40.0, -56.0), (70.0, -29.0), (100.0, 27.0), (120.0, 59.0)]),
            ("t16dash", (0.333, 0.217), 0.040, "oiltemp", &[(30.0, -63.0), (50.0, -57.0), (90.0, -30.0), (120.0, 27.0), (140.0, 60.0)])],
        "c07" => vec![("mstdash", (0.710, 0.168), 0.036, "water", MB)],
        "murasama" => vec![("mowdash", (0.6875, 0.181), 0.036, "water", MB)],
        "c08" => vec![("08dash", (0.225, 0.315), 0.037, "water", VEGLIA), ("08dash", (0.497, 0.193), 0.037, "oiltemp", VEGLIA)],
        "ferrari" => vec![("ferdash", (0.281, 0.152), 0.037, "water", VEGLIA), ("ferdash", (0.362, 0.102), 0.037, "oiltemp", VEGLIA)],
        "coventry" => vec![("condash", (0.664, 0.150), 0.051, "water", &[(0.0, -135.0), (120.0, 135.0)]), ("condash", (0.748, 0.266), 0.045, "oiltemp", &[(0.0, -135.0), (160.0, 135.0)])],
        "eagle" => vec![("masdash", (0.451, 0.090), 0.042, "water", &[(25.0, -160.0), (50.0, -140.0), (60.0, -115.0), (70.0, -85.0), (80.0, -50.0), (90.0, 5.0), (100.0, 80.0), (110.0, 145.0)])],
        "lotus" => vec![("d50dash", (0.645, 0.072), 0.037, "water", &[(30.0, 35.0), (120.0, 320.0)])],
        _ => vec![],
    }
}

pub fn dial_frame_best(parts: &[Part], tex: &str, uv: (f32, f32), ru: f32, eye: Vec3) -> Option<crate::interior::DialFrame> {
    let (mut best, mut bm): (Option<(&Part, usize, f32, f32, f32)>, f32) = (None, f32::NEG_INFINITY);
    for p in parts.iter().filter(|p| p.tex.eq_ignore_ascii_case(tex)) {
        for t in 0..tris(p) {
            let u: Vec<[f32; 2]> = (0..3).map(|k| p.uv[3 * t + k]).collect();
            let d = (u[1][0] - u[0][0]) * (u[2][1] - u[0][1]) - (u[2][0] - u[0][0]) * (u[1][1] - u[0][1]);
            if d.abs() < 1e-9 { continue; }
            let b2 = ((uv.0 - u[0][0]) * (u[2][1] - u[0][1]) - (u[2][0] - u[0][0]) * (uv.1 - u[0][1])) / d;
            let b3 = ((u[1][0] - u[0][0]) * (uv.1 - u[0][1]) - (uv.0 - u[0][0]) * (u[1][1] - u[0][1])) / d;
            let m = (1.0 - b2 - b3).min(b2).min(b3);
            if m > bm { bm = m; best = Some((p, t, d, b2, b3)); }
        }
    }
    let (p, t, d, b2, b3) = best?;
    if bm < -0.25 { return None; }
    let pp: Vec<Vec3> = (0..3).map(|k| Vec3::from(p.pos[3 * t + k])).collect();
    let uu: Vec<[f32; 2]> = (0..3).map(|k| p.uv[3 * t + k]).collect();
    let c = pp[0] + b2 * (pp[1] - pp[0]) + b3 * (pp[2] - pp[0]);
    let (e1, e2) = (pp[1] - pp[0], pp[2] - pp[0]);
    let right = ((e1 * (uu[2][1] - uu[0][1]) - e2 * (uu[1][1] - uu[0][1])) / d) * ru;
    let up = -((-e1 * (uu[2][0] - uu[0][0]) + e2 * (uu[1][0] - uu[0][0])) / d) * ru;
    let mut n = right.cross(up).normalize();
    if n.dot(eye - c) < 0.0 { n = -n; }
    let sgn = if (Quat::from_axis_angle(n, 0.1) * up).dot(right) > 0.0 { 1.0 } else { -1.0 };
    Some(crate::interior::DialFrame { c, right, up, n, sgn })
}

pub fn drop_static_needles(parts: &mut Vec<Part>, frames: &[crate::interior::DialFrame]) {
    if frames.is_empty() { return; }
    for p in parts.iter_mut() {
        keep_tris(p, |t| {
            let (a, b, c) = (Vec3::from(t[0]), Vec3::from(t[1]), Vec3::from(t[2]));
            let em = (a - b).length().max((b - c).length()).max((a - c).length());
            let thin = em < 0.07 && (b - a).cross(c - a).length() / 2.0 / (em * em) < 0.15;
            if !thin { return true; }
            let g = (a + b + c) / 3.0;
            !frames.iter().any(|f| { let w = g - f.c; let h = w.dot(f.n); h.abs() < 0.03 && (w - h * f.n).length() < 1.15 * f.right.length() })
        });
    }
    parts.retain(|p| !p.pos.is_empty());
}

pub fn load55(view: &Path, name: &str, lotus: &Interior, lotus_dir: &Path, chassis_off: [f32; 2]) -> Result<Team, String> {
    let mut fs: Vec<String> = std::fs::read_dir(view).map_err(|e| e.to_string())?.flatten().map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| { let l = n.to_lowercase(); l.len() > 5 && l.ends_with("d.3do") && l[..l.len() - 5].chars().all(|c| c.is_ascii_alphanumeric()) }).collect();
    fs.sort();
    let f = fs.into_iter().next().ok_or_else(|| format!("{}: no <x>d.3do", view.display()))?;
    let fold = view.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default().split('-').next().unwrap_or("").to_string();
    load(view, &f, name, lotus, lotus_dir, name, Some(Set55 { fold: &fold, chassis_off }))
}

pub fn glove_fit(set55: bool) -> (f32, f32) {
    let mut g = if set55 { (1.0, 1.0) } else { (1.0, 0.9) };
    if let Some(v) = std::env::var("RV_GLOVE").ok().map(|s| s.split(',').filter_map(|x| x.parse::<f32>().ok()).collect::<Vec<_>>()).filter(|v| v.len() == 2) { g = (v[0], v[1]); }
    g
}

pub fn arm_limits(key: &str, set55: bool, c: Vec3) -> (Vec3, crate::sleeve::ArmSpec) {
    let _ = key;
    let (mut rel, mut sp) = if set55 { (Vec3::new(-0.45, -0.25, 0.21), crate::sleeve::ArmSpec { ezmax: 0.17, baggy: 0.048, into: 0.0, ..Default::default() }) } else { (Vec3::new(-0.55, -0.12, 0.15), crate::sleeve::ArmSpec { ezmax: 0.13, baggy: 0.036, into: 0.02, ..Default::default() }) };
    if let Some(v) = std::env::var("RV_ARM_REL").ok().map(|s| s.split(',').filter_map(|x| x.parse::<f32>().ok()).collect::<Vec<_>>()).filter(|v| v.len() == 3) { rel = Vec3::new(v[0], v[1], v[2]); }
    if let Some(v) = std::env::var("RV_ARM_SP").ok().map(|s| s.split(',').filter_map(|x| x.parse::<f32>().ok()).collect::<Vec<_>>()).filter(|v| v.len() == 4) { sp.upper = v[0]; sp.fore = v[1]; sp.ezmax = v[2]; sp.baggy = v[3]; }
    if let Some(v) = std::env::var("RV_ARM_INTO").ok().and_then(|s| s.parse::<f32>().ok()) { sp.into = v; }
    (Vec3::new(c.x + rel.x, c.y + rel.y, rel.z), sp)
}

fn team_planar() -> bool { std::env::var("RV_TEAM_PLANAR").map_or(true, |v| v != "0") }

#[allow(clippy::too_many_arguments)]
fn past_cut(ps: &mut Vec<Part>, parsed: &racer_data::parse3do::Parsed, team_view: &Path, file: &str, key: &str, base: &Opts, cml: f32, mtex: &[String], lotus_face: Option<(f32, f32)>, set55: Option<&Set55>) {
    let tkey = |tr: &[[f32; 3]]| -> [u32; 9] { let mut k = [0u32; 9]; for i in 0..3 { for j in 0..3 { k[3 * i + j] = tr[i][j].to_bits(); } } k };
    let skey = |tr: &[[f32; 3]]| -> [u32; 9] { let mut v = [[0u32; 3]; 3]; for i in 0..3 { v[i] = [tr[i][0].to_bits(), tr[i][1].to_bits(), tr[i][2].to_bits()]; } v.sort(); let mut k = [0u32; 9]; for i in 0..3 { k[3 * i..3 * i + 3].copy_from_slice(&v[i]); } k };
    let tf = face_centre(ps, "plaface").or_else(|| if set55.is_some() { face_centre(ps, "*face") } else { None });
    let (mut dx, mut dy) = match (tf, lotus_face) { (Some(a), Some(l)) => (l.0 - a.0, l.1 - a.1), _ => (0.0, 0.0) };
    let vp = match set55 { Some(t) => { let (ex, ey) = eye55(t.fold); dx += ex; dy += ey - eye55_raise(t.fold); viewpoint(&format!("55/{}", t.fold)) } None => viewpoint(key) };
    let eye = Vec3::new(vp.eye.x - dx, vp.eye.y - dy, 0.0);
    let facing = |tr: &[[f32; 3]]| { let (a, b, c) = (Vec3::from(tr[0]), Vec3::from(tr[1]), Vec3::from(tr[2])); (b - a).cross(c - a).dot((a + b + c) / 3.0 - eye) };
    let all = extract(&parsed.mesh, &Opts { maxlat: 9.0, ..base.clone() });
    let front = all.iter().filter(|p| p.tex.eq_ignore_ascii_case("mirror")).flat_map(|p| p.pos.chunks_exact(3).map(|tr| facing(tr))).sum::<f32>().signum();
    if front == 0.0 { return; }
    let own: Option<std::collections::HashSet<[u32; 9]>> = set55.and_then(|_| open_mesh_o(team_view, file, &ParseOpts { env: EnvOpts { lod_pick_max: true, ..EnvOpts::default() }, ..ParseOpts::default() }))
        .map(|mx| extract(&mx.mesh, &Opts { maxlat: 9.0, ..base.clone() }).iter().flat_map(|p| p.pos.chunks_exact(3).map(skey).collect::<Vec<_>>()).collect());
    let have: std::collections::HashSet<[u32; 9]> = ps.iter().flat_map(|p| p.pos.chunks_exact(3).map(tkey)).collect();
    let mut n = 0usize;
    for mut p in all {
        let l = p.tex.to_lowercase();
        if mtex.contains(&p.tex) || is_static_mirror(&l) || is_win(&l) || is_running_gear(&l) || is_arm(&l) || is_hand(&l) || is_wheel(&l) || is_skip(&l) || l.ends_with("shift") || l.ends_with("face") || l.ends_with("suit") { continue; }
        keep_tris(&mut p, |tr| tr.iter().any(|v| v[2].abs() > cml) && !have.contains(&tkey(tr)) && own.as_ref().is_none_or(|o| o.contains(&skey(tr))) && facing(tr) * front > 0.0);
        if p.pos.is_empty() { continue; }
        n += tris(&p);
        if std::env::var_os("RV_PASTCUT_LOG").is_some() { let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]); for v in &p.pos { for i in 0..3 { let x = if i == 2 { v[i].abs() } else { v[i] }; lo[i] = lo[i].min(x); hi[i] = hi[i].max(x); } } eprintln!("pastcut {key}: {} {} tris x {:.2}..{:.2} y {:.2}..{:.2} |z| {:.2}..{:.2}", p.tex, tris(&p), lo[0], hi[0], lo[1], hi[1], lo[2], hi[2]); }
        match ps.iter_mut().find(|q| q.tex == p.tex) { Some(q) => { q.pos.extend(p.pos); q.nrm.extend(p.nrm); q.uv.extend(p.uv); q.col.extend(p.col); } None => ps.push(p) }
    }
    if std::env::var_os("RV_PASTCUT_LOG").is_some() { eprintln!("pastcut {key}: eye {eye:?} front {front} -> {n} triangles back"); }
}

pub fn load(team_view: &Path, file: &str, key: &str, lotus: &Interior, lotus_dir: &Path, name: &str, set55: Option<Set55>) -> Result<Team, String> {
    let stem_f = file.to_lowercase().trim_end_matches(".3do").to_string();
    let folder_tail: &str = &stem_f[..stem_f.len().saturating_sub(1)];
    let parsed = open_mesh(team_view, file).ok_or_else(|| format!("{}: no {file}", team_view.display()))?;
    let vis = if key == "Eagle" { (0.87f32, 0.79f32, 0.69f32) } else { (0.84f32, 0.84f32, 0.85f32) };
    let base = Opts { track: false, exclude: vec!["ltraymap".into(), "lshad".into()], paint_lift: 0.0, livery: format!("{folder_tail}d"), planar_livery: team_planar(), planar_visor: Some([vis.0, vis.1, vis.2]), ..Default::default() };
    let cml = set55.as_ref().map_or(0.30, |t| maxlat55(t.fold));
    let mut ps = extract(&parsed.mesh, &Opts { maxlat: cml, ..base.clone() });
    if cml > 0.30 { ps.retain(|p| !is_running_gear(&p.tex)); }
    if let (Some(t), true) = (&set55, std::env::var_os("RV_MAXLAT_TEX_OFF").is_none()) {
        if let Some((ml, texs, bx)) = maxlat_tex55(t.fold) {
            let mut wide = extract(&parsed.mesh, &Opts { maxlat: ml, ..base.clone() });
            wide.retain(|p| texs.contains(&p.tex.to_lowercase().as_str()));
            if let Some((bxx, bxy)) = bx { for p in wide.iter_mut() { keep_tris(p, |tr| { let c = cen(tr); !(tr.iter().any(|v| v[2].abs() > cml) && c.x > bxx && c.y > bxy) }); } wide.retain(|p| !p.pos.is_empty()); }
            ps.retain(|p| !texs.contains(&p.tex.to_lowercase().as_str()));
            ps.extend(wide);
        }
    }
    if let (Some(t), true) = (&set55, std::env::var_os("RV_EXTSCREEN_OFF").is_none()) {
        let etex = extscreen55(t.fold);
        let key = |tr: &[[f32; 3]]| -> [u32; 9] { let mut k = [0u32; 9]; for i in 0..3 { for j in 0..3 { k[3 * i + j] = tr[i][j].to_bits(); } } k };
        if let Some(mx) = open_mesh_o(team_view, file, &ParseOpts { env: EnvOpts { lod_pick_max: true, ..EnvOpts::default() }, ..ParseOpts::default() }) {
            let mut st: std::collections::HashSet<[u32; 9]> = Default::default();
            for p in extract(&mx.mesh, &Opts { maxlat: cml, ..base.clone() }) {
                if !(is_win(&p.tex) || etex.contains(&p.tex.to_lowercase().as_str())) { continue; }
                for tr in p.pos.chunks_exact(3) { st.insert(key(tr)); }
            }
            let mut gb = [f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY, 0.0f32];
            let mut ng = 0usize;
            for p in ps.iter().filter(|p| is_win(&p.tex)) {
                for tr in p.pos.chunks_exact(3) {
                    if st.contains(&key(tr)) { continue; }
                    ng += 1;
                    for v in tr { gb[0] = gb[0].min(v[0]); gb[1] = gb[1].max(v[0]); gb[2] = gb[2].min(v[1]); gb[3] = gb[3].max(v[1]); gb[4] = gb[4].max(v[2].abs()); }
                }
            }
            if ng > 0 {
                for p in ps.iter_mut().filter(|p| is_win(&p.tex)) { keep_tris(p, |tr| st.contains(&key(tr))); }
                ps.retain(|p| !p.pos.is_empty());
            }
            if ng > 0 && !etex.is_empty() {
                for p in ps.iter_mut().filter(|p| etex.contains(&p.tex.to_lowercase().as_str())) {
                    keep_tris(p, |tr| { let c = cen(tr); st.contains(&key(tr)) || !(gb[0] - 0.04 < c.x && c.x < gb[1] + 0.04 && gb[2] - 0.04 < c.y && c.y < gb[3] + 0.04 && c.z.abs() < gb[4] + 0.04) });
                }
                ps.retain(|p| !p.pos.is_empty());
            }
            if !etex.is_empty() && std::env::var_os("RV_MIRSTALK_OFF").is_none() {
                let glass: Vec<Vec3> = extract(&parsed.mesh, &Opts { maxlat: 9.0, only: vec!["mirror".into()], ..base.clone() }).iter().flat_map(|p| p.pos.iter().map(|v| Vec3::from(*v))).collect();
                let mut cs: Vec<(Vec3, f32)> = vec![];
                for side in [1.0f32, -1.0] {
                    let g: Vec<Vec3> = glass.iter().copied().filter(|v| v.z * side > 0.0).collect();
                    if g.is_empty() { continue; }
                    let (y0, y1) = g.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |a, v| (a.0.min(v.y), a.1.max(v.y)));
                    cs.push((g.iter().copied().sum::<Vec3>() / g.len() as f32, MIRSTALK_RADII * (y1 - y0) / 2.0));
                }
                for p in ps.iter_mut().filter(|p| etex.contains(&p.tex.to_lowercase().as_str())) {
                    keep_tris(p, |tr| st.contains(&key(tr)) || !cs.iter().any(|(c, r)| cen(tr).distance(*c) < *r));
                }
                ps.retain(|p| !p.pos.is_empty());
            }
        }
    }
    let full = extract(&parsed.mesh, &base);
    let mut bx: std::collections::BTreeMap<String, (f32, f32, f32, f32)> = Default::default();
    for p in &full { for v in &p.pos { let o = bx.entry(p.tex.clone()).or_insert((f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY)); *o = (o.0.min(v[0]), o.1.max(v[0]), o.2.min(v[1]), o.3.max(v[2].abs())); } }
    let mtex: Vec<String> = bx.iter().filter(|(t, (x0, x1, y0, zm))| if set55.is_some() {
            let l = t.to_lowercase(); (l == "mirror" || l.ends_with("rim")) && *y0 >= 0.2 && (0.28..=0.50).contains(zm)
        } else { !t.starts_with("__") && *x0 >= 0.3 && *x1 <= 0.8 && *y0 >= 0.2 && (0.28..=0.45).contains(zm) && !is_static_mirror(t) }).map(|(t, _)| t.clone()).collect();
    ps.retain(|p| !is_static_mirror(&p.tex) && !mtex.contains(&p.tex));
    ps.extend(extract(&parsed.mesh, &Opts { only: mtex.clone(), ..base.clone() }));
    let lotus_face = open_mesh(lotus_dir, "lotd.3do").and_then(|m| face_centre(&extract(&m.mesh, &Opts { maxlat: 0.30, ..base.clone() }), "plaface"));
    if set55.is_some() && std::env::var_os("RV_PASTCUT_OFF").is_none() { past_cut(&mut ps, &parsed, team_view, file, key, &base, cml, &mtex, lotus_face, set55.as_ref()); }
    if let (Some(t), true) = (&set55, std::env::var_os("RV_MIRMOUNT_OFF").is_none()) {
        let fold = t.fold;
        let k: f32 = std::env::var("RV_MIRMOUNT_K").ok().and_then(|s| s.parse().ok()).unwrap_or(MIRMOUNT_RADII);
        let mut cs: Vec<(Vec3, f32)> = vec![];
        for side in [1.0f32, -1.0] {
            let g: Vec<Vec3> = ps.iter().filter(|p| p.tex.eq_ignore_ascii_case("mirror")).flat_map(|p| p.pos.iter().map(|v| Vec3::from(*v))).filter(|v| v.z * side > 0.0).collect();
            if g.is_empty() { continue; }
            let c = g.iter().copied().sum::<Vec3>() / g.len() as f32;
            let (y0, y1) = g.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |a, v| (a.0.min(v.y), a.1.max(v.y)));
            cs.push((c, k * (y1 - y0) / 2.0));
        }
        let tf = face_centre(&ps, "plaface").or_else(|| face_centre(&ps, "*face"));
        let (fx, fy) = match (tf, lotus_face) { (Some(a), Some(l)) => (l.0 - a.0, l.1 - a.1), _ => (0.0, 0.0) };
        let (ex5, ey5) = eye55(fold);
        let eye = Vec3::new(crate::interior::EYE_MESH[0] - fx - ex5, crate::interior::EYE_MESH[1] - fy - (ey5 - eye55_raise(fold)), 0.0);
        let facing = |tr: &[[f32; 3]]| { let (a, b, c) = (Vec3::from(tr[0]), Vec3::from(tr[1]), Vec3::from(tr[2])); (b - a).cross(c - a).dot((a + b + c) / 3.0 - eye) };
        let front = ps.iter().filter(|p| p.tex.eq_ignore_ascii_case("mirror")).flat_map(|p| p.pos.chunks_exact(3).map(|tr| facing(tr))).sum::<f32>().signum();
        if !cs.is_empty() {
            let key = |tr: &[[f32; 3]]| -> [u32; 9] { let mut k = [0u32; 9]; for i in 0..3 { for j in 0..3 { k[3 * i + j] = tr[i][j].to_bits(); } } k };
            let have: std::collections::HashSet<[u32; 9]> = ps.iter().flat_map(|p| p.pos.chunks_exact(3).map(key)).collect();
            let mut mount = extract(&parsed.mesh, &Opts { maxlat: 9.0, ..base.clone() });
            mount.retain(|p| !(p.tex.eq_ignore_ascii_case("mirror") || mtex.contains(&p.tex) || is_static_mirror(&p.tex) || is_win(&p.tex) || is_running_gear(&p.tex) || is_arm(&p.tex) || is_hand(&p.tex) || is_wheel(&p.tex) || p.tex.to_lowercase().ends_with("shift")));
            let skey = |tr: &[[f32; 3]]| -> [u32; 9] { let mut v = [[0u32; 3]; 3]; for i in 0..3 { v[i] = [tr[i][0].to_bits(), tr[i][1].to_bits(), tr[i][2].to_bits()]; } v.sort(); let mut k = [0u32; 9]; for i in 0..3 { k[3 * i..3 * i + 3].copy_from_slice(&v[i]); } k };
            let ext = std::env::var_os("RV_MIRMOUNT_EXT").is_some();
            let own: std::collections::HashSet<[u32; 9]> = if ext { Default::default() } else {
                open_mesh_o(team_view, file, &ParseOpts { env: EnvOpts { lod_pick_max: true, ..EnvOpts::default() }, ..ParseOpts::default() })
                    .map(|mx| extract(&mx.mesh, &Opts { maxlat: 9.0, ..base.clone() }).iter().flat_map(|p| p.pos.chunks_exact(3).map(skey).collect::<Vec<_>>()).collect()).unwrap_or_default() };
            let past: Vec<(usize, usize)> = mount.iter().enumerate().flat_map(|(i, p)| p.pos.chunks_exact(3).enumerate().filter(|(_, tr)| tr.iter().any(|v| v[2].abs() > cml) && !have.contains(&key(tr)) && (ext || own.contains(&skey(tr)))).map(move |(j, _)| (i, j))).collect();
            let mut par: Vec<usize> = (0..past.len()).collect();
            fn root(par: &mut [usize], mut i: usize) -> usize { while par[i] != i { par[i] = par[par[i]]; i = par[i]; } i }
            let mut first: std::collections::HashMap<[u32; 3], usize> = Default::default();
            for (n, &(i, j)) in past.iter().enumerate() {
                for v in &mount[i].pos[3 * j..3 * j + 3] {
                    let vk = [v[0].to_bits(), v[1].to_bits(), v[2].to_bits()];
                    match first.get(&vk) { Some(&m) => { let (a, b) = (root(&mut par, n), root(&mut par, m)); par[a] = b; } None => { first.insert(vk, n); } }
                }
            }
            let mut inside: std::collections::HashMap<usize, Vec<bool>> = Default::default();
            for (n, &(i, j)) in past.iter().enumerate() {
                let r = root(&mut par, n);
                let e = inside.entry(r).or_insert_with(|| vec![true; cs.len()]);
                for (g, (c, rr)) in cs.iter().enumerate() { if mount[i].pos[3 * j..3 * j + 3].iter().any(|v| Vec3::from(*v).distance(*c) > *rr) { e[g] = false; } }
            }
            let mut keep: Vec<std::collections::HashSet<usize>> = vec![Default::default(); mount.len()];
            for (n, &(i, j)) in past.iter().enumerate() { let r = root(&mut par, n); if inside[&r].iter().any(|&b| b) { keep[i].insert(j); } }
            for (i, p) in mount.iter_mut().enumerate() { let mut j = 0usize; keep_tris(p, |tr| { let k = keep[i].contains(&j); j += 1; k && facing(tr) * front > 0.0 }); }
            mount.retain(|p| !p.pos.is_empty());
            if std::env::var_os("RV_MIRMOUNT_LOG").is_some() { eprintln!("mirmount {name}: {}", mount.iter().map(|p| format!("{}:{}", p.tex, p.pos.len() / 3)).collect::<Vec<_>>().join(" ")); }
            ps.extend(mount);
        }
    }
    let xmin = |f: &dyn Fn(&str) -> bool| ps.iter().filter(|p| f(&p.tex)).flat_map(|p| p.pos.iter().map(|v| v[0])).fold(f32::INFINITY, f32::min);
    let xhi = xmin(&is_dash_hi);
    let dlo: Vec<String> = { let mut v: Vec<String> = vec![]; for p in &ps { if is_dash_lo(&p.tex) && xmin(&|t| t == p.tex) < xhi && !v.contains(&p.tex) { v.push(p.tex.clone()); } } v };
    if xhi.is_finite() {
        let cut = xhi + if key == "Honda" { -0.15 } else { 0.12 };
        for p in ps.iter_mut().filter(|p| p.tex.eq_ignore_ascii_case(&format!("{folder_tail}d"))) { keep_tris(p, |t| t.iter().map(|v| v[0]).fold(f32::MIN, f32::max) <= cut); }
    }
    let stem_l = format!("{folder_tail}d");
    let mut flat: Vec<Part> = vec![];
    let mut visor: Vec<Part> = vec![];
    let planar = team_planar();
    for p in ps.iter_mut().filter(|p| p.tex.eq_ignore_ascii_case(&stem_l)) {
        let mut f = Part::default();
        let uv = p.uv.clone();
        let mut i = 0usize;
        let (pos, nrm, col) = (p.pos.clone(), p.nrm.clone(), p.col.clone());
        let is_vis = |c: [f32; 3]| (c[0] - vis.0).abs() < 0.04 && (c[1] - vis.1).abs() < 0.04 && (c[2] - vis.2).abs() < 0.04;
        keep_tris(p, |_| { let k = i; i += 1; !(is_flat_uv(uv[3 * k]) && (!planar || is_vis(col[3 * k]))) });
        let mut vz = Part { tex: String::new(), ..Default::default() };
        for t in 0..pos.len() / 3 { if is_flat_uv(uv[3 * t]) && (!planar || is_vis(col[3 * t])) { let c = col[3 * t]; let visor = is_vis(c); let dst = if visor { &mut vz } else { &mut f }; for j in 3 * t..3 * t + 3 { dst.pos.push(pos[j]); dst.nrm.push(nrm[j]); dst.uv.push([0.0, 0.0]); dst.col.push(col[j]); } } }
        if !f.pos.is_empty() { flat.push(f); }
        if !vz.pos.is_empty() { visor.push(vz); }
    }
    ps.extend(flat);
    if let Ok(v) = std::env::var("RV_TEAM_STEMX") { let b: Vec<f32> = v.split(',').filter_map(|x| x.parse().ok()).collect(); for p in ps.iter_mut().filter(|p| p.tex.eq_ignore_ascii_case(&stem_l)) { keep_tris(p, |t| { let c = cen(t); !(c.x >= b[0] && c.x < b[1]) }); } }
    ps.retain(|p| !dlo.contains(&p.tex));
    ps.retain(|p| !team_drop(folder_tail).contains(&p.tex.to_lowercase().as_str()));
    if std::env::var_os("RV_TEAM_CLEAN_OFF").is_none() {
        for p in ps.iter_mut().filter(|p| p.tex.is_empty()) {
            let cols = p.col.clone();
            let mut i = 0usize;
            keep_tris(p, |_| { let c = cols[3 * i]; i += 1; !(c[0] > 0.55 && c[1] > 0.40 && c[2] < 0.40 && c[0] > c[2] + 0.22) });
            for t in 0..p.pos.len() / 3 {
                let c = p.col[3 * t];
                let zmx = p.pos[3 * t][1].max(p.pos[3 * t + 1][1]).max(p.pos[3 * t + 2][1]);
                let h = if c[1] > c[0] + 0.04 && c[1] > c[2] + 0.04 && zmx >= 0.22 { [0.07, 0.24, 0.12] } else { [0.10, 0.105, 0.115] };
                for k in 3 * t..3 * t + 3 { p.col[k] = h; }
            }
        }
        ps.retain(|p| !p.pos.is_empty());
    }
    let team_face = face_centre(&ps, "plaface").or_else(|| if set55.is_some() { face_centre(&ps, "*face") } else { None });
    let (mut dx, mut dy) = match (team_face, lotus_face) { (Some(t), Some(l)) => (l.0 - t.0, l.1 - t.1), _ => (0.0, 0.0) };
    let mut seat = Vec3::ZERO;
    if std::env::var_os("RV_TEAM_PARTS").is_some() { eprintln!("seat {key}: face shift d = ({dx:.4}, {dy:.4})"); }
    if set55.is_none() { seat = seat67(key); }
    if let Some(t) = &set55 {
        let (ex, ey) = eye55(t.fold); let ey = ey - eye55_raise(t.fold);
        dx += ex; dy += ey;
        seat = Vec3::new(t.chassis_off[0] - (-0.55) - dx, t.chassis_off[1] - 0.30 - dy, 0.0);
        for (tex, x0, x1, y0, y1, zb) in archcut55(t.fold) {
            for p in ps.iter_mut().filter(|p| p.tex.eq_ignore_ascii_case(tex)) { keep_tris(p, |tr| { let c = cen(tr); !(x0 < c.x && c.x < x1 && y0 < c.y && c.y < y1 && c.z.abs() < zb) }); }
        }
        if let Some((tex, x)) = dashcut55(t.fold) { for p in ps.iter_mut().filter(|p| p.tex.eq_ignore_ascii_case(tex)) { keep_tris(p, |tr| cen(tr).x >= x); } }
        if t.fold == "eagle" { for p in ps.iter_mut().filter(|p| is_hand(&p.tex)) { p.tex = "colhand".into(); } }
    }
    let arms: Vec<Part> = ps.iter().filter(|p| is_arm(&p.tex)).cloned().collect();
    let mut lever: Vec<Part> = ps.iter().filter(|p| p.tex.to_lowercase().ends_with("shift")).cloned().collect();
    if set55.is_none() && std::env::var_os("RV_LEVER67_JULIA").is_none() {
        let wide: Vec<Part> = extract(&parsed.mesh, &Opts { maxlat: 0.45, ..base.clone() }).into_iter().filter(|p| p.tex.to_lowercase().ends_with("shift") && !p.pos.is_empty()).collect();
        if !wide.is_empty() { lever = wide; }
    }
    let mut screens: Vec<Part> = if screens_off() { vec![] } else { ps.iter().filter(|p| is_win(&p.tex) && !p.pos.is_empty()).cloned().collect() };
    if screens_off() { visor.clear(); }
    if let (Some(t), false) = (&set55, screens.is_empty()) {
        let fv: Vec<[f32; 3]> = parsed.mesh.tris.iter().filter(|t| t.tex.to_lowercase().ends_with("face")).flat_map(|t| t.p).collect();
        if !fv.is_empty() {
            let n = fv.len() as f64;
            let ce = eye55(t.fold);
            let eye = [fv.iter().map(|v| v[0] as f64).sum::<f64>() / n - ce.0 as f64, fv.iter().map(|v| v[1] as f64).sum::<f64>() / n, fv.iter().map(|v| v[2] as f64).sum::<f64>() / n - ce.1 as f64];
            if let Some(me) = open_mesh_o(team_view, file, &ParseOpts { eye: Some(eye), ..ParseOpts::default() }) {
                let tkey = |tr: &[[f32; 3]]| -> [u32; 9] { let mut k = [0u32; 9]; for i in 0..3 { for j in 0..3 { k[3 * i + j] = tr[i][j].to_bits(); } } k };
                let es: std::collections::HashSet<[u32; 9]> = extract(&me.mesh, &Opts { maxlat: cml, ..base.clone() }).iter().filter(|p| is_win(&p.tex)).flat_map(|p| p.pos.chunks_exact(3).map(tkey).collect::<Vec<_>>()).collect();
                let n0: usize = screens.iter().map(tris).sum();
                for p in screens.iter_mut() { keep_tris(p, |tr| es.contains(&tkey(tr))); }
                screens.retain(|p| !p.pos.is_empty());
                if std::env::var_os("RV_TEAM_PARTS").is_some() { eprintln!("eyecull {key}: eye {eye:?}: screen {n0} -> {} triangles", screens.iter().map(tris).sum::<usize>()); }
            }
        }
    }
    let mut glassy_parts: Vec<Part> = Vec::new();
    if !screens_off() && std::env::var_os("RV_HALFCLEAR_JULIA").is_none() {
        if let Ok(f) = crate::folder::Folder::open(team_view) {
            let glassy: Vec<usize> = ps.iter().enumerate().filter(|(_, p)| !is_win(&p.tex) && !is_skip(&p.tex) && f.texture(&p.tex).is_some_and(|t| half_clear(p, &t))).map(|(i, _)| i).collect();
            for i in glassy.into_iter().rev() { glassy_parts.push(ps.remove(i)); }
        }
    }
    ps.retain(|p| !is_skip(&p.tex) && !is_win(&p.tex) && !(set55.is_some() && (is_wheel55_lo(&p.tex) || { let l = p.tex.to_lowercase(); l.ends_with("face") || l.ends_with("suit") || l == "tempfade" || l.ends_with("scrn") })) && !p.tex.to_lowercase().ends_with("shift"));
    if let Some(t) = &set55 { if t.fold != "c07" { recrease_normals(&mut ps, 60.0); } }
    if let Ok(ex) = std::env::var("RV_TEAM_EXCLUDE") { let ex: Vec<String> = ex.to_lowercase().split(',').map(|s| s.to_string()).collect(); ps.retain(|p| !ex.contains(&(if p.tex.is_empty() { "_none_".to_string() } else { p.tex.to_lowercase() }))); }
    ps.retain(|p| !p.pos.is_empty());
    let mut arms = arms;
    for p in ps.iter_mut().chain(arms.iter_mut()).chain(lever.iter_mut()).chain(screens.iter_mut()).chain(visor.iter_mut()).chain(glassy_parts.iter_mut()) { for v in p.pos.iter_mut() { v[0] += dx; v[1] += dy; } }
    if std::env::var_os("RV_HEADBOX_OFF").is_none() {
        let e = viewpoint(&set55.as_ref().map_or(key.to_string(), |t| format!("55/{}", t.fold))).eye;
        for p in ps.iter_mut() { keep_tris(p, |tr| !in_head(tr, e)); }
        ps.retain(|p| !p.pos.is_empty());
    }
    if set55.is_none() && folder_tail.eq_ignore_ascii_case("c26") && std::env::var_os("RV_BULKHEAD_JULIA").is_none() {
        for p in ps.iter_mut().filter(|p| p.tex.eq_ignore_ascii_case("c26d")) { keep_tris(p, |tr| !(tr.iter().all(|v| (0.84..0.86).contains(&v[0])) && cen(tr).y < 0.2)); }
    }
    if let (Some(t), true) = (&set55, std::env::var_os("RV_MIRHOUSE_OFF").is_none()) {
        let gv: Vec<Vec3> = ps.iter().filter(|p| p.tex.eq_ignore_ascii_case("mirror")).flat_map(|p| p.pos.iter().map(|v| Vec3::from(*v))).collect();
        if !mtex.is_empty() && !gv.is_empty() && t.fold != "c07" {
            let (mut gx, mut gy, mut gz) = ([f32::INFINITY, f32::NEG_INFINITY], [f32::INFINITY, f32::NEG_INFINITY], [f32::INFINITY, f32::NEG_INFINITY]);
            for v in &gv { gx = [gx[0].min(v.x), gx[1].max(v.x)]; gy = [gy[0].min(v.y), gy[1].max(v.y)]; gz = [gz[0].min(v.z.abs()), gz[1].max(v.z.abs())]; }
            let (ex, ey) = (crate::interior::EYE_MESH[0], crate::interior::EYE_MESH[1]);
            let gm = (gx[0] + gx[1]) / 2.0;
                        for p in ps.iter_mut().filter(|p| !mtex.contains(&p.tex)) {
                keep_tris(p, |tr| {
                    let c = cen(tr); let (cx, cy, cz) = (c.x, c.y, c.z.abs());
                    let mut hit = false;
                    if gx[0] - 0.15 <= cx && cx <= gx[1] + 0.005 && cx - ex > 0.05 {
                        let k = (gm - ex) / (cx - ex); let (py, pz) = (ey + (cy - ey) * k, cz * k);
                        hit = gy[0] <= py && py <= gy[1] && gz[0] <= pz && pz <= gz[1];
                    }
                    hit |= gx[0] - 0.04 <= cx && cx <= gx[1] + 0.04 && gy[0] <= cy && cy <= gy[1] && gz[0] <= cz && cz <= gz[1];
                    let n = (Vec3::from(tr[1]) - Vec3::from(tr[0])).cross(Vec3::from(tr[2]) - Vec3::from(tr[0]));
                    if !hit && gx[0] - 0.08 <= cx && cx <= gx[1] + 0.08 && gy[0] - 0.06 <= cy && cy <= gy[1] && gz[0] - 0.03 <= cz && cz <= gz[1] + 0.05 {
                        hit = n.x * (cx - ex) + n.y * (cy - ey) + n.z * c.z < 0.0;
                    }
                    if !hit && (cx - gm).abs() <= 0.05 {
                        let (hy, hz) = (0.3 * (gy[1] - gy[0]), 0.3 * (gz[1] - gz[0]));
                        hit = n.x.abs() > 0.9 * n.length() && gy[0] - hy <= cy && cy <= gy[1] + hy && gz[0] - hz <= cz && cz <= gz[1] + hz;
                    }
                    !hit
                });
            }
            ps.retain(|p| !p.pos.is_empty());
        }
    }
    let stem = format!("{folder_tail}d");
    for p in ps.iter_mut().filter(|p| p.tex.is_empty() || p.tex.eq_ignore_ascii_case(&stem)) {
        let untex = p.tex.is_empty();
        let cols = p.col.clone();
        let mut idx = 0usize;
        keep_tris(p, |t| {
            let c = cen(t); let i = idx; idx += 1;
            let dark = !untex || cols[3 * i..3 * i + 3].iter().all(|c| c[0].max(c[1]).max(c[2]) < 0.2);
            !(dark && c.x > 0.40 && c.x < 0.60 && c.z.abs() > 0.18 && c.z.abs() < 0.31 && c.y > 0.24)
        });
    }
    let (mut steer, mut hands, mut rest): (Vec<Part>, Vec<Part>, Vec<Part>) = (vec![], vec![], vec![]);
    for p in ps { if is_wheel(&p.tex) { steer.push(p) } else if is_hand(&p.tex) { hands.push(p) } else { rest.push(p) } }
    let (mut c, mut nrm, mut n) = (Vec3::ZERO, Vec3::ZERO, 0.0f32);
    for p in steer.iter().filter(|p| !p.tex.to_lowercase().ends_with("stlog")) { for (v, nn) in p.pos.iter().zip(&p.nrm) { c += Vec3::from(*v); nrm += Vec3::from(*nn); n += 1.0; } }
    let sw_center = if n > 0.0 { c / n } else { Vec3::ZERO };
    let mut sw_axis = nrm.normalize_or_zero();
    if sw_axis == Vec3::ZERO { sw_axis = lotus.sw_axis; }
    if sw_axis.dot(lotus.sw_axis) < 0.0 { sw_axis = -sw_axis; }
    let grip = if key.starts_with("55") || key.contains(' ') { 0.0 } else { 20.0f32.to_radians() };
    let mut cuffs: [Vec<[f32; 3]>; 2] = [vec![], vec![]];
    let bent = !crate::sleeve::grip_julia();
    let mut fcs = [Vec3::ZERO; 2];
    let mut hand_split: Vec<usize> = vec![];
    let mut wrist: [Option<(usize, Vec3)>; 2] = [None, None];
    {
        let mut pairs: Vec<[Part; 2]> = vec![];
        for p in hands.iter() {
            let mut halves = [Part { tex: p.tex.clone(), ..Default::default() }, Part { tex: p.tex.clone(), ..Default::default() }];
            for t in 0..tris(p) {
                let zc = (p.pos[3 * t][2] + p.pos[3 * t + 1][2] + p.pos[3 * t + 2][2]) / 3.0;
                let h = &mut halves[(zc <= 0.0) as usize];
                for k in 3 * t..3 * t + 3 { h.pos.push(p.pos[k]); h.nrm.push(p.nrm[k]); h.uv.push(p.uv[k]); h.col.push(p.col[k]); }
            }
            let [mut a, mut b] = halves;
            if grip != 0.0 {
                rotate(&mut a, Quat::from_axis_angle(sw_axis, grip), sw_center);
                rotate(&mut b, Quat::from_axis_angle(sw_axis, -grip), sw_center);
            }
            pairs.push([a, b]);
        }
        if bent {
            let gl = glove_fit(set55.is_some());
            for k in 0..2 {
                let mut side: Vec<Part> = pairs.iter_mut().map(|pr| std::mem::take(&mut pr[k])).collect();
                fcs[k] = crate::interior::grip93(&mut side, sw_axis, sw_center, gl.0, gl.1);
                for (pr, h) in pairs.iter_mut().zip(side) { pr[k] = h; }
            }
        }
        for (p, [mut a, mut b]) in hands.iter_mut().zip(pairs) {
            for (k, h) in [&a, &b].into_iter().enumerate() { cuffs[k].extend(h.pos.iter().copied()); }
            if crate::interior::glove_caps() {
                for (k, h) in [&mut a, &mut b].into_iter().enumerate() {
                    let n0 = h.pos.len();
                    crate::sleeve::glove_cap(h);
                    if let Some(w) = crate::sleeve::fan_centre(&h.pos[n0..]) { if wrist[k].map_or(true, |o| w.0 > o.0) { wrist[k] = Some(w); } }
                }
            }
            hand_split.push(a.pos.len());
            *p = Part { tex: p.tex.clone(), pos: [a.pos, b.pos].concat(), nrm: [a.nrm, b.nrm].concat(), uv: [a.uv, b.uv].concat(), col: [a.col, b.col].concat(), ..Default::default() };
        }
    }
    let tkey = set55.as_ref().map_or(folder_tail, |t| t.fold);
    let eye = Vec3::new(0.46, 0.40, 0.0);
    let spec = tach_spec(tkey, set55.is_some());
    let tach = spec.as_ref().and_then(|t| dial_frame_best(&rest, t.0, t.1, t.2, eye));
    let tach_lift = match (&tach, std::env::var_os("RV_NEEDLE_CLEAR").is_none() && set55.is_some()) {
        (Some(f), true) => {
            let o = Vec3::from(crate::interior::EYE_MESH); let d = f.c - o; let len = d.length(); let mut lift = 0.003f32;
            for p in rest.iter().filter(|p| spec.as_ref().map_or(false, |t| p.tex.eq_ignore_ascii_case(t.0))) { for tr in p.pos.chunks_exact(3) {
                let (v0, v1, v2) = (Vec3::from(tr[0]), Vec3::from(tr[1]), Vec3::from(tr[2]));
                let (e1, e2) = (v1 - v0, v2 - v0); let h = d.cross(e2); let a = e1.dot(h); if a.abs() < 1e-9 { continue; }
                let ff = 1.0 / a; let sv = o - v0; let u = ff * sv.dot(h); if !(0.0..=1.0).contains(&u) { continue; }
                let q = sv.cross(e1); let v = ff * d.dot(q); if v < 0.0 || u + v > 1.0 { continue; }
                let t = ff * e2.dot(q); let gap = (1.0 - t) * len;
                if t > 0.0 && gap > 0.001 && gap < 0.03 { lift = lift.max(gap + 0.003); }
            } }
            lift
        }
        _ => 0.003,
    };
    let team_tach = tach.as_ref().and(spec.as_ref()).map(|t| (t.3, t.4, t.5, t.6));
    let lamp = if set55.is_some() { lamp_spec(tkey).and_then(|l| dial_frame_best(&rest, l.0, l.1, l.2, eye)) } else { None };
    let team_dials: Vec<(&'static str, Vec<(f64, f64)>, crate::interior::DialFrame)> = if set55.is_some() { dials55(tkey) } else { dials67(tkey) }
        .into_iter().filter_map(|(tex, uv, ru, sym, sc)| dial_frame_best(&rest, tex, uv, ru, eye).map(|f| (sym, sc.to_vec(), f))).collect();
    let mut rest = rest;
    let frames: Vec<crate::interior::DialFrame> = tach.iter().copied().chain(team_dials.iter().map(|d| d.2)).collect();
    drop_static_needles(&mut rest, &frames);
    let (mirrors, dash): (Vec<Part>, Vec<Part>) = rest.into_iter().partition(|p| mtex.contains(&p.tex));
    let shoulder = Vec3::new(0.0, -0.28, 0.42);
    let mut sleeves = vec![];
    for (k, side) in [1.0f32, -1.0].into_iter().enumerate() {
        let mut part = Part::default();
        for p in &arms {
            if part.tex.is_empty() { part.tex = p.tex.clone(); }
            for t in 0..tris(p) {
                let zc = (p.pos[3 * t][2] + p.pos[3 * t + 1][2] + p.pos[3 * t + 2][2]) / 3.0;
                if (zc > 0.0) != (side > 0.0) { continue; }
                for j in 3 * t..3 * t + 3 { part.pos.push(p.pos[j]); part.nrm.push(p.nrm[j]); part.uv.push(p.uv[j]); part.col.push(p.col[j]); }
            }
        }
        if part.pos.is_empty() { continue; }
        if set55.is_some() && round_arms() { if let Some(r) = crate::sleeve::round_arm(&part) { part = r; } }
        let (bshoulder, mut spec) = arm_limits(key, set55.is_some(), sw_center);
        let shoulder = if bent { bshoulder } else { shoulder };
        let sh = Vec3::new(shoulder.x, shoulder.y, side * shoulder.z);
        let fist = if cuffs[k].is_empty() { hands.iter().flat_map(|p| p.pos.iter().copied()).filter(|v| (v[2] > 0.0) == (side > 0.0)).collect() } else { cuffs[k].clone() };
        if let Some(c) = (if bent { wrist[k].map(|w| w.1) } else { None }).or_else(|| crate::sleeve::cuff_point(&fist, sh)) { if let Some(mut sl) = crate::sleeve::Sleeve::new_with(side, part, c, shoulder, if bent { crate::sleeve::ARM_THICK } else if set55.is_some() { 0.8 } else { 1.2 }) { sl.into = (TEAM_CUFF_INTO, TEAM_CUFF_INTO); sl.roll_wheel = true; if bent { sl.bent = true; sl.fc = fcs[k]; spec.strip_r = crate::sleeve::strip_radii(&sl.part, sl.w, sl.e); spec.into_max = if set55.is_some() { 0.7 } else { 0.4 } * (sl.cuff - fcs[k]).length(); if set55.is_some() { spec.wrist_max = 2.3; } sl.arm = spec; } if (set55.is_some() || bent) && crate::interior::glove_caps() { crate::sleeve::glove_cap(&mut sl.part); } sleeves.push(sl); } }
    }
    if std::env::var_os("RV_ARMS_DEBUG").is_some() {
        eprintln!("armsload {key}: sw_center {sw_center:?} axis {sw_axis:?} fc {fcs:?}");
        for sl in &sleeves { eprintln!("armsload {key}: side {} strip len {:.3} radii {:?} cuff {:?} wheel-dist {:.3}", sl.side, (sl.e - sl.w).length(), crate::sleeve::strip_radii(&sl.part, sl.w, sl.e), sl.cuff, (sl.cuff - sw_center).length()); }
        let sh0 = arm_limits(key, set55.is_some(), sw_center).0 + Vec3::new(0.3, 0.0, 0.0);
        for (x0, x1, y0, y1) in [(sh0.x - 0.15, sh0.x + 0.15, sh0.y - 0.30, sh0.y + 0.05), (sh0.x + 0.1, sh0.x + 0.35, sh0.y - 0.30, sh0.y + 0.05), (sh0.x - 0.15, sh0.x + 0.35, sh0.y - 0.45, sh0.y + 0.2)] {
            let mut zs: Vec<f32> = dash.iter().flat_map(|p| p.pos.iter()).filter(|v| v[0] > x0 && v[0] < x1 && v[1] > y0 && v[1] < y1 && v[2].abs() > 0.1).map(|v| v[2].abs()).collect();
            zs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            eprintln!("armsload {key}: tub |z| in x[{x0:.2},{x1:.2}] y[{y0:.2},{y1:.2}]: n {} min {:.3} p5 {:.3} med {:.3}", zs.len(), zs.first().copied().unwrap_or(9.0), zs.get(zs.len() / 20).copied().unwrap_or(9.0), zs.get(zs.len() / 2).copied().unwrap_or(9.0));
        }
    }
    let shifter = lotus.shifter.as_ref().and_then(|ls| {
        let foot = crate::interior::lever_foot(&lever)?;
        let tip = crate::interior::lever_tip(&lever, foot);
        let lname = key.to_lowercase();
        let mir = (lname == "brm") != (ls.gate_pivot.z < 0.0);
        let d0 = if lname == "cooper" { Vec3::new(0.0, 0.0, 0.05) } else { Vec3::ZERO };
        let d = if mir { d0 + Vec3::new(0.05, 0.045, 0.0) } else { d0 };
        Some(crate::interior::Shifter { parts: lever.clone(), foot, gate_pivot: ls.gate_pivot, gate_move: ls.gate_move, len: ls.len, team: Some(crate::interior::TeamLever { tip, d, mir }) })
    });
    if std::env::var_os("RV_TEAM_PARTS").is_some() {
        for (what, list) in [("dash", &dash), ("mirror", &mirrors), ("wheel", &steer), ("hand", &hands), ("screen", &screens), ("visor", &visor)] {
            for p in list.iter() {
                let (mut lo, mut hi, mut ulo, mut uhi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3], [f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
                for v in &p.pos { for i in 0..3 { lo[i] = lo[i].min(v[i]); hi[i] = hi[i].max(v[i]); } }
                for u in &p.uv { for i in 0..2 { ulo[i] = ulo[i].min(u[i]); uhi[i] = uhi[i].max(u[i]); } }
                eprintln!("teampart {key} {what} '{}' {} tris x {:.3}..{:.3} y {:.3}..{:.3} z {:.3}..{:.3} uv {:.3}..{:.3} / {:.3}..{:.3}", p.tex, tris(p), lo[0], hi[0], lo[1], hi[1], lo[2], hi[2], ulo[0], uhi[0], ulo[1], uhi[1]);
            }
        }
    }
    let interior = Interior { screen: vec![], shifter, dash, gauges: vec![], steer, hands, hand_split: if bent { hand_split } else { vec![] }, sleeves, mirrors, sw_center, sw_axis, tach, dials: vec![], glass_tex: "mirror", team_tach, tach_lift, team_dials, lamp };
    let textures = crate::folder::Folder::open(team_view)?;
    let win_alpha67 = if set55.is_none() && std::env::var_os("RV_WINRIM_JULIA").is_none() && !screens_off() {
        for p in &screens {
            if let Some(t) = textures.texture(&p.tex) {
                let mut c: racer_data::mip::Rgba = (*t).clone();
                for px in c.px.chunks_exact_mut(4) { if px[3] < 215 { px[3] = (px[3] as f32 * TEAM_WIN_ALPHA).round() as u8; } }
                textures.lend(&p.tex, std::rc::Rc::new(c));
            }
        }
        1.0
    } else { TEAM_WIN_ALPHA };
    if std::env::var_os("RV_GLASSNOISE_JULIA").is_none() {
        for p in &screens {
            if let Some(t) = textures.texture(&p.tex).filter(|t| noisy_glass(p, t)) {
                let mut c: racer_data::mip::Rgba = (*t).clone();
                for px in c.px.chunks_exact_mut(4) { px[0] = 204; px[1] = 216; px[2] = 222; px[3] = (px[3] as f32 * TEAM_WIN_ALPHA).round() as u8; }
                textures.lend(&p.tex, std::rc::Rc::new(c));
            }
        }
    }
    Ok(Team { shift: (dx, dy), maxlat: cml, view: viewpoint(&set55.as_ref().map_or(key.to_string(), |t| format!("55/{}", t.fold))), interior, textures, name: name.to_string(), seat, grade: grade_for(set55.is_some()), set55: set55.is_some(), arm_grade: Some(if set55.is_some() { (1.0, 0.55) } else { (1.6, 1.0) }), flat: if set55.as_ref().map_or(false, |t| t.fold == "c07") { Some((0.86, 0.10)) } else { None },
        screen_alpha: if set55.is_some() { TEAM_WIN_ALPHA55 } else { win_alpha67 }, screen_fill: if set55.is_some() { TEAM_WIN_AMB55 } else { 0.7 }, screens, visor, glassy: glassy_parts })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glass_is_told_by_the_texels_its_triangles_take() {
        let t = racer_data::mip::Rgba { w: 4, h: 1, px: vec![0, 0, 0, 0, 200, 200, 200, 128, 128, 128, 128, 255, 20, 230, 40, 255] };
        let tri = |u: f32| Part { tex: "x".into(), pos: vec![[0.0; 3]; 3], nrm: vec![[0.0; 3]; 3], uv: vec![[u, 0.5]; 3], col: vec![[1.0; 3]; 3], ..Default::default() };
        assert!(half_clear(&tri(0.375), &t) && !half_clear(&tri(0.625), &t));
        assert_eq!((clear_share(&tri(0.125), &t), clear_share(&tri(0.625), &t)), (1.0, 0.0));
        assert!(noisy_glass(&tri(0.875), &t) && !noisy_glass(&tri(0.625), &t) && !noisy_glass(&tri(0.125), &t));
    }

    #[test]
    fn texture_names_are_sorted_as_julia_sorts_them() {
        assert!(is_hand("312hnd") && is_hand("handho") && is_hand("t81hn3") && !is_hand("312arms"));
        assert!(is_arm("312arms") && is_arm("t1garm2") && !is_arm("arms") && !is_arm("312hnd"));
        assert!(is_wheel("312ster") && is_wheel("300stlog") && is_wheel("t1gster") && !is_wheel("312body"));
        assert!(is_skip("plaface") && is_skip("p03helm") && is_skip("312sho") && is_skip("hokne") && !is_skip("312black"));
        assert!(is_dash_hi("fdashl") && is_dash_hi("115rdash") && is_dash_hi("t1gd2hl") && !is_dash_hi("fdasha"));
        assert!(is_dash_lo("fdasha") && is_dash_lo("300dsh") && is_dash_lo("t1gd2sh") && !is_dash_lo("fdashl"));
        assert!(is_static_mirror("312mext") && is_static_mirror("fmirtex") && is_static_mirror("115rte2") && !is_static_mirror("mirror") && !is_static_mirror("312m"));
        assert_eq!(tach_spec("c26", false).unwrap().0, "fdashl");
        assert_eq!(tach_spec("brabham", true).unwrap().3, 192.5);
        assert!(tach_spec("nothing", true).is_none());
        assert!(is_dash_tex("v55dash") && is_dash_tex("t1gd2hl") && is_dash_tex("300dshr") && !is_dash_tex("312black"));
        assert!(is_win("fglass") && is_win("300win") && !is_win("312black"));
    }
    #[test]
    fn every_1967_team_has_its_own_cockpit() {
        let root = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/SAT/jrpkg/data/gamedata");
        if !root.join("cars/1967-X/c26").exists() { return; }
        let cache = std::env::temp_dir().join(format!("racer_view_team_{}", std::process::id()));
        std::fs::create_dir_all(&cache).unwrap();
        let lotus = crate::cars::load_car(&root, &cache, &crate::cars::YOU).unwrap();
        let lint = lotus.interior.as_ref().unwrap();
        let lv = racer_data::carset::folder_view(&root.join("cars/cars67/lotus"), &cache).unwrap();
        { let ls = lint.shifter.as_ref().unwrap(); eprintln!("Lotus: foot {:?} gate_move {:?} len {} tris {}", ls.foot, ls.gate_move, ls.len, ls.parts.iter().map(|p| p.pos.len() / 3).sum::<usize>()); }
        for (spec, _) in crate::cars::ALL.iter().filter(|a| !a.0.lotus) {
            let tail = spec.folder.strip_prefix("1967-X/").unwrap();
            let tv = racer_data::carset::folder_view(&root.join("cars").join(spec.folder), &cache).unwrap();
            let t = load(&tv, &format!("{tail}d.3do"), spec.name, lint, &lv, spec.name, None).unwrap_or_else(|e| panic!("{}: {e}", spec.name));
            let i = &t.interior;
            assert!(i.steer.iter().any(|p| p.tex.to_lowercase().ends_with("ster")), "{}: the wheel", spec.name);
            assert!(!i.hands.is_empty() && !i.dash.is_empty(), "{}: gloves and dash", spec.name);
            assert!(!i.mirrors.is_empty() && i.glass_tex == "mirror", "{}: mirrors", spec.name);
            assert!(i.tach.is_some() && i.team_tach.is_some(), "{}: the rev needle", spec.name);
            assert!(i.team_dials.len() == dials67(tail).len() || spec.name == "BRM", "{}: dials {}", spec.name, i.team_dials.len());
            assert!(i.sw_axis.dot(lint.sw_axis) > 0.0, "{}: the wheel turns the Lotus' way", spec.name);
            let sh = i.shifter.as_ref().unwrap_or_else(|| panic!("{}: no gear lever", spec.name));
            assert!(!sh.parts.is_empty() && sh.team.is_some(), "{}: the lever", spec.name);
            eprintln!("{}: lever tex {:?} found {:?}", spec.name, sh.parts.iter().map(|p| (p.tex.clone(), p.pos.len() / 3, p.col.first().copied())).collect::<Vec<_>>(), sh.parts.iter().map(|p| t.textures.texture(&p.tex).is_some()).collect::<Vec<_>>());
            for p in &sh.parts { if let Some(tx) = t.textures.texture(&p.tex) { let n = (tx.px.len() / 4) as f64; let m = |k: usize| tx.px.chunks_exact(4).map(|q| q[k] as f64).sum::<f64>() / n; eprintln!("{}: lever texture {} {}x{} mean rgba {:.1} {:.1} {:.1} {:.1}", spec.name, p.tex, tx.w, tx.h, m(0), m(1), m(2), m(3)); } }
            let tip = sh.team.unwrap().tip;
            let at = |l: f32, f: f32| sh.matrix(l, f).transform_point3(tip);
            eprintln!("{}: lever foot {:?} tip {:?} neutral {:?} 1st {:?} 5th {:?}", spec.name, sh.foot, tip, at(0.0, 0.0), at(-1.0, 1.0), at(1.0, 1.0));
            assert!(at(0.0, 0.0).distance(at(-1.0, 1.0)) > 0.02 && at(-1.0, 1.0).distance(at(1.0, 1.0)) > 0.02, "{}: the knob moves", spec.name);
            for p in i.dash.iter().chain(&i.mirrors) { assert!(!is_skip(&p.tex) && !is_wheel(&p.tex) && !is_win(&p.tex), "{}: {}", spec.name, p.tex); }
        }
        let _ = std::fs::remove_dir_all(cache);
    }
    #[test]
    fn the_1955_cockpits_are_seated_by_julias_rule() {
        assert_eq!(eye55("c07"), (-0.43, 0.021));
        assert_eq!((eye55_raise("brm"), eye55_raise("c07"), eye55_raise("c08")), (0.023, 0.034, 0.006));
        assert!(["brm", "c07", "c08"].iter().all(|f| eye55_pitch(f) == 0.0));
        assert!(["brabham", "eagle", "ferrari", "lotus", "murasama", "coventry"].iter().all(|f| eye55_raise(f) == 0.0));
        assert_eq!(maxlat55("c07"), 0.85);
        assert_eq!(maxlat55("brabham"), 0.30);
        assert_eq!(maxlat55("c08"), 0.85, "R-26: the Ferrari 625 keeps its sides and mirror mounts");
        assert_eq!((grade_for(true), grade_for(false)), ((1.0, 0.62), (1.2, 0.78)), "R-26: the 1955 cockpits' light");
        assert_eq!(dashcut55("brabham"), Some(("v55dash", -0.30)));
        assert!(is_wheel("vteerh2") && is_wheel55_lo("vteerl2") && !is_wheel55("vteerl2"));
        let root = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/SAT/jrpkg/data/gamedata");
        if !root.join("Mods/GEM+/classic55.cst").exists() { return; }
        let cache = std::env::temp_dir().join(format!("racer_view_t55_{}", std::process::id()));
        std::fs::create_dir_all(&cache).unwrap();
        let lotus = crate::cars::load_car(&root, &cache, &crate::cars::YOU).unwrap();
        let lv = racer_data::carset::folder_view(&root.join("cars/cars67/lotus"), &cache).unwrap();
        let e = crate::cars::entrants_in(&root, &cache, "55s0", 2).unwrap();
        let m = crate::cars::load_car(&root, &cache, &e.you).unwrap();
        let t = load55(std::path::Path::new(e.you.view.unwrap()), e.you.name, lotus.interior.as_ref().unwrap(), &lv, [m.body_off[0], m.body_off[1]]).unwrap();
        assert!(t.seat.x.abs() < 1.5 && t.seat.y.abs() < 0.6 && t.seat.z == 0.0, "seat {:?}", t.seat);
        assert!(!t.interior.steer.is_empty() && !t.interior.dash.is_empty());
        assert!(t.interior.sw_axis.dot(lotus.interior.as_ref().unwrap().sw_axis) > 0.0);
        let _ = std::fs::remove_dir_all(cache);
    }
    #[test]
    fn every_1955_cockpit_has_its_brake_lamp_on_the_rev_counter() {
        let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1.0 && (a.1 - b.1).abs() < 0.01;
        assert!(near(crate::band::lamp_at("lotus"), (124.0, 0.49)) && near(crate::band::lamp_at("brabham"), (179.0, 0.41)) && near(crate::band::lamp_at("c08"), (4.0, 0.41)),
                "{:?} {:?} {:?}", crate::band::lamp_at("lotus"), crate::band::lamp_at("brabham"), crate::band::lamp_at("c08"));
        assert_eq!(crate::band::lamp_at("nothing"), (45.0, 0.51));
        let root = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/SAT/jrpkg/data/gamedata");
        if !root.join("Mods/GEM+/classic55.cst").exists() { return; }
        let cache = std::env::temp_dir().join(format!("racer_view_lamp55_{}", std::process::id()));
        std::fs::create_dir_all(&cache).unwrap();
        let lotus = crate::cars::load_car(&root, &cache, &crate::cars::YOU).unwrap();
        let lv = racer_data::carset::folder_view(&root.join("cars/cars67/lotus"), &cache).unwrap();
        for k in 0..9 {
            let key = format!("55s{k}");
            let e = crate::cars::entrants_in(&root, &cache, &key, 0).unwrap();
            let m = crate::cars::load_car(&root, &cache, &e.you).unwrap();
            let t = load55(std::path::Path::new(e.you.view.unwrap()), e.you.name, lotus.interior.as_ref().unwrap(), &lv, [m.body_off[0], m.body_off[1]]).unwrap();
            let (l, d) = (t.interior.lamp.unwrap_or_else(|| panic!("{key}: no brake lamp")), t.interior.tach.unwrap_or_else(|| panic!("{key}: no rev counter")));
            let off = (l.c - d.c).length();
            eprintln!("{key}: lamp {:.3} m from the rev counter's hub ({:.2} of its radius), dot radius {:.1} mm", off, off / d.right.length(), 1000.0 * l.right.length());
            assert!(off > 0.01 && off < 0.15, "{key}: the lamp sits by the rev counter ({off} m)");
            assert!(l.right.length() > 0.001 && l.right.length() < 0.01, "{key}: a dot's size");
            assert!(l.disc(0.0025, 16).len() == 48);
        }
        let _ = std::fs::remove_dir_all(cache);
    }
    #[test]
    fn the_glove_turns_with_the_wheel_and_the_sleeve_stays_on_the_cuff() {
        let root = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/SAT/jrpkg/data/gamedata");
        if !root.join("cars/1967-X/c26").exists() || !root.join("Mods/GEM+/classic55.cst").exists() { return; }
        let cache = std::env::temp_dir().join(format!("racer_view_r3arm_{}", std::process::id()));
        std::fs::create_dir_all(&cache).unwrap();
        let lotus = crate::cars::load_car(&root, &cache, &crate::cars::YOU).unwrap();
        let lint = lotus.interior.as_ref().unwrap();
        let lv = racer_data::carset::folder_view(&root.join("cars/cars67/lotus"), &cache).unwrap();
        let mut cockpits: Vec<(String, Interior)> = vec![];
        {
            let spec = crate::cars::ALL.iter().map(|a| a.0).find(|s| s.name == "Ferrari").unwrap();
            let tail = spec.folder.strip_prefix("1967-X/").unwrap();
            let tv = racer_data::carset::folder_view(&root.join("cars").join(spec.folder), &cache).unwrap();
            cockpits.push(("Ferrari".into(), load(&tv, &format!("{tail}d.3do"), spec.name, lint, &lv, spec.name, None).unwrap().interior));
            let e = crate::cars::entrants_in(&root, &cache, "55s0", 2).unwrap();
            let m = crate::cars::load_car(&root, &cache, &e.you).unwrap();
            cockpits.push(("55s0".into(), load55(std::path::Path::new(e.you.view.unwrap()), e.you.name, lint, &lv, [m.body_off[0], m.body_off[1]]).unwrap().interior));
        }
        for (name, i) in &cockpits {
            assert!(!i.sleeves.is_empty() && i.sleeves.iter().all(|s| s.bent), "{name}: bent arms");
            for sl in &i.sleeves {
                let ang = |p: Vec3| { let r = p - i.sw_center; let r = r - i.sw_axis * r.dot(i.sw_axis); let u = (Vec3::Y - i.sw_axis * Vec3::Y.dot(i.sw_axis)).normalize(); i.sw_axis.dot(u.cross(r)).atan2(u.dot(r)) };
                let a0 = ang(sl.fc);
                for wheel in [0.0f32, -0.6, 0.6, -1.4, 1.4, -2.5, 2.5] {
                    let q = Quat::from_axis_angle(i.sw_axis, wheel);
                    let fc_b = i.sw_center + q * (sl.fc - i.sw_center);
                    let d = (ang(fc_b) - a0 - wheel + 3.0 * std::f32::consts::PI).rem_euclid(2.0 * std::f32::consts::PI) - std::f32::consts::PI;
                    assert!(d.abs() < 1e-3, "{name} side {}: glove centre turned {d} rad off the wheel at {wheel}", sl.side);
                    let (pos, _, rot) = sl.pose_arm(wheel, i.sw_axis, i.sw_center);
                    let cuff_w = fc_b + q * (rot * (sl.cuff - sl.fc));
                    let near = pos.iter().map(|p| Vec3::from(*p).distance(cuff_w)).fold(f32::INFINITY, f32::min);
                    assert!(near < 0.06, "{name} side {}: the sleeve ends {near} m off the glove's cuff at wheel {wheel}", sl.side);
                }
            }
        }
        let _ = std::fs::remove_dir_all(cache);
    }
    #[test]
    fn the_1955_mirrors_keep_their_stalks() {
        let root = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/SAT/jrpkg/data/gamedata");
        if !root.join("Mods/GEM+/classic55.cst").exists() || std::env::var_os("RV_MIRMOUNT_OFF").is_some() { return; }
        let cache = std::env::temp_dir().join(format!("racer_view_r18_{}", std::process::id()));
        std::fs::create_dir_all(&cache).unwrap();
        let lotus = crate::cars::load_car(&root, &cache, &crate::cars::YOU).unwrap();
        let lv = racer_data::carset::folder_view(&root.join("cars/cars67/lotus"), &cache).unwrap();
        for key in ["55s3", "55s2"] {
            let e = crate::cars::entrants_in(&root, &cache, key, 1).unwrap();
            let m = crate::cars::load_car(&root, &cache, &e.you).unwrap();
            let t = load55(std::path::Path::new(e.you.view.unwrap()), e.you.name, lotus.interior.as_ref().unwrap(), &lv, [m.body_off[0], m.body_off[1]]).unwrap();
            let i = &t.interior;
            for side in [1.0f32, -1.0] {
                let g: Vec<Vec3> = i.mirrors.iter().filter(|p| p.tex.eq_ignore_ascii_case("mirror")).flat_map(|p| p.pos.iter().map(|v| Vec3::from(*v))).filter(|v| v.z * side > 0.0).collect();
                assert!(!g.is_empty(), "{key} side {side}: glass");
                let c = g.iter().copied().sum::<Vec3>() / g.len() as f32;
                let r = MIRMOUNT_RADII * (g.iter().map(|v| v.y).fold(f32::MIN, f32::max) - g.iter().map(|v| v.y).fold(f32::MAX, f32::min)) / 2.0;
                let past: Vec<f32> = i.dash.iter().filter(|p| !["mascpit", "masdash"].contains(&p.tex.to_lowercase().as_str())).flat_map(|p| p.pos.chunks_exact(3)).filter(|tr| tr.iter().any(|v| v[2].abs() > 0.30) && tr.iter().any(|v| v[2] * side > 0.0)).map(|tr| tr.iter().map(|v| Vec3::from(*v).distance(c)).fold(0.0, f32::max)).collect();
                assert!(past.iter().filter(|d| **d <= r).count() >= 4, "{key} side {side}: {} mount triangles", past.len());
                if std::env::var_os("RV_PASTCUT_OFF").is_some() { assert!(past.iter().all(|d| *d <= r + 1e-4), "{key} side {side}: a piece past the cut away from the glass"); }
            }
        }
        let _ = std::fs::remove_dir_all(cache);
    }
}

pub fn round_arms() -> bool { std::env::var_os("RV_ARM55_BOX").is_none() }
