// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::parse3do::{Mesh3do, Tri};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Default)]
pub struct Part {
    pub tex: String,
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    pub col: Vec<[f32; 3]>,
    pub rank: Vec<u16>,
}

#[derive(Clone, Debug)]
pub struct Opts {
    pub track: bool,
    pub exclude: Vec<String>,
    pub maxlat: f32,
    pub drop_green: bool,
    pub skip_ptypes: Vec<u32>,
    pub exclude_groups: Vec<i64>,
    pub include_groups: Vec<i64>,
    pub drop_unbound: bool,
    pub livery: String,
    pub paint_lift: f32,
    pub only: Vec<String>,
    pub planar_livery: bool,
    pub planar_visor: Option<[f32; 3]>,
    pub flatcol: bool,
}
impl Default for Opts {
    fn default() -> Self {
        Opts { track: true, exclude: vec!["ltraymap".into(), "lshad".into()], maxlat: f32::INFINITY, drop_green: false, skip_ptypes: vec![], exclude_groups: vec![], include_groups: vec![], drop_unbound: false, livery: String::new(), paint_lift: 0.02, only: vec![], planar_livery: false, planar_visor: None, flatcol: false }
    }
}

const PLANAR_U0: f32 = 0.37;
const PLANAR_UW: f32 = 0.184;

fn edge(a: [f32; 3], b: [f32; 3]) -> f32 { ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() }
fn cross_n(p: &[[f32; 3]; 3]) -> [f32; 3] {
    let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
    let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
    [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]]
}
fn triarea(p: &[[f32; 3]; 3]) -> f32 { let n = cross_n(p); 0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() }
fn cmax(t: &Tri) -> f32 { t.p.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs())) }
fn qk(p: [f32; 3]) -> [i32; 3] { [(p[0] * 2000.0).round_ties_even() as i32, (p[1] * 2000.0).round_ties_even() as i32, (p[2] * 2000.0).round_ties_even() as i32] }

fn traygreen(c: [f32; 3]) -> bool { c[1] > 0.45 && c[0] < 0.30 && c[2] < 0.30 }

fn triplane(p: &[[f32; 3]; 3]) -> [f32; 4] {
    let (a, b, c) = (p[0], p[1], p[2]);
    let n = [(b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]), (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]), (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])];
    let l = ((n[0] * n[0] + n[1] * n[1]) + n[2] * n[2]).sqrt();
    if l < 1e-9 { return [0.0; 4]; }
    let n = [n[0] / l, n[1] / l, n[2] / l];
    [n[0], n[1], n[2], (n[0] * a[0] + n[1] * a[1]) + n[2] * a[2]]
}
fn in_plane(p: &[[f32; 3]; 3], planes: &[[f32; 4]]) -> bool {
    let q = triplane(p);
    if q[0] == 0.0 && q[1] == 0.0 && q[2] == 0.0 { return false; }
    for pl in planes {
        let dot = (q[0] * pl[0] + q[1] * pl[1]) + q[2] * pl[2];
        let sgn = if dot > 0.0 { 1.0f32 } else if dot < 0.0 { -1.0 } else { 0.0 };
        if dot.abs() >= 0.995 && (q[3] - sgn * pl[3]).abs() <= 0.03 { return true; }
    }
    false
}

pub fn extract(m: &Mesh3do, o: &Opts) -> Vec<Part> {
    let istray = |tex: &str| tex.ends_with("traymap") || tex.ends_with("shad");
    let mut kept: Vec<&Tri> = Vec::new();
    for (i, t) in m.tris.iter().enumerate() {
        if !o.only.is_empty() && !o.only.contains(&t.tex) { continue; }
        let l = edge(t.p[0], t.p[1]).max(edge(t.p[1], t.p[2])).max(edge(t.p[0], t.p[2]));
        let a = triarea(&t.p);
        if !(l.is_finite() && a.is_finite() && cmax(t) < 5e4) { continue; }
        if o.exclude.iter().any(|e| *e == t.tex) { continue; }
        if t.p.iter().all(|p| p[1] > o.maxlat) || t.p.iter().all(|p| p[1] < -o.maxlat) { continue; }
        if t.p.iter().any(|p| p[1].abs() > o.maxlat) { continue; }
        let ok = if o.track { a >= 1e-7 } else {
            !istray(&t.tex) && !(t.tex.is_empty() && o.drop_green && traygreen(t.col)) && l <= 2.0 && a >= 1e-7 && !(a > 0.0 && l / (2.0 * a / l) > 200.0)
        };
        if !ok { continue; }
        if o.skip_ptypes.contains(&t.ptype) { continue; }
        let g = m.groups.get(i).copied().unwrap_or(0);
        if o.exclude_groups.contains(&g) { continue; }
        if !o.include_groups.is_empty() && !o.include_groups.contains(&g) { continue; }
        if o.drop_unbound && t.tex.is_empty() && !t.flat { continue; }
        kept.push(t);
    }
    if o.track {
        kept.sort_by_key(|t| t.tex.is_empty());
        let mut seen: HashSet<[i64; 4]> = HashSet::new();
        kept.retain(|t| {
            let c = |k: usize| ((t.p[0][k] + t.p[1][k] + t.p[2][k]) / 3.0 * 64.0).round_ties_even() as i64;
            seen.insert([c(0), c(1), c(2), (triarea(&t.p) * 1e5).round_ties_even() as i64])
        });
    }
    let mut tris: Vec<Tri> = kept.into_iter().cloned().collect();
    if o.track && o.paint_lift != 0.0 {
        for t in tris.iter_mut() {
            if !(t.tex.is_empty() || (t.flat && t.tex == o.livery)) { continue; }
            let n = cross_n(&t.p);
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if n[2].abs() > 0.95 * l { for p in t.p.iter_mut() { p[2] += o.paint_lift; } }
        }
    }
    if o.planar_livery && !o.livery.is_empty() {
        let near = |a: f32, b: f32| (a - b).abs() < 0.04;
        let vc = o.planar_visor.unwrap_or([0.75, 0.64, 0.22]);
        let is_visor = |t: &Tri| near(t.col[0], vc[0]) && near(t.col[1], vc[1]) && near(t.col[2], vc[2]);
        if o.planar_visor.is_none() { tris.retain(|t| !(t.flat && t.tex == o.livery && is_visor(t))); }
        for t in tris.iter_mut().filter(|t| t.flat && t.tex == o.livery && !is_visor(t)) {
            for i in 0..3 {
                let p = t.p[i];
                t.uv[i] = if t.n[i][2].abs() < 0.5 { [0.3, 0.42] } else { [PLANAR_U0 - PLANAR_UW * p[1], 0.25 + 0.25 * ((p[0] + 0.18) / 1.22).clamp(0.0, 1.0)] };
            }
        }
    }
    let crease: f32 = if o.track { 0.5 } else { -2.0 };
    let mut nlist: HashMap<[i32; 3], Vec<[f32; 3]>> = HashMap::new();
    for t in &tris { for i in 0..3 { nlist.entry(qk(t.p[i])).or_default().push(t.n[i]); } }
    let smooth = |p: [f32; 3], fb: [f32; 3]| -> [f32; 3] {
        let mut s = [0.0f32; 3];
        if let Some(v) = nlist.get(&qk(p)) {
            for n in v { if crease <= -1.0 || n[0] * fb[0] + n[1] * fb[1] + n[2] * fb[2] >= crease { for k in 0..3 { s[k] += n[k]; } } }
        }
        let l = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt();
        if l < 1e-6 { fb } else { [s[0] / l, s[1] / l, s[2] / l] }
    };
    let texplanes: Vec<[f32; 4]> = if o.flatcol { tris.iter().filter(|t| !t.flat && !t.tex.is_empty()).map(|t| triplane(&t.p)).collect() } else { vec![] };
    let mut groups: Vec<Part> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for t in &tris {
        let key = if o.flatcol && t.flat && !in_plane(&t.p, &texplanes) { "__flat__".to_string() } else { t.tex.clone() };
        let k = *index.entry(key.clone()).or_insert_with(|| { groups.push(Part { tex: key, ..Default::default() }); groups.len() - 1 });
        let g = &mut groups[k];
        let order = if o.track { [0, 1, 2] } else { [0, 2, 1] };
        for i in order {
            let (p, n) = (t.p[i], smooth(t.p[i], t.n[i]));
            g.pos.push([p[0], p[2], -p[1]]);
            g.nrm.push([n[0], n[2], -n[1]]);
            g.uv.push(t.uv[i]);
            g.col.push(t.col);
        }
    }
    let hs: Vec<u64> = groups.iter().map(|g| crate::jdict::hash_str(&g.tex)).collect();
    let order = crate::jdict::dict_order(&hs);
    let mut slots: Vec<Option<Part>> = groups.into_iter().map(Some).collect();
    order.into_iter().map(|i| slots[i].take().unwrap()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tri(z: f32, tex: &str) -> Tri {
        Tri { p: [[0.0, 0.0, z], [4.0, 0.0, z], [0.0, 4.0, z]], n: [[0.0, 0.0, 1.0]; 3], uv: [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], tex: tex.into(), col: [0.5; 3], flat: false, ptype: 0 }
    }
    #[test]
    fn duplicates_collapse_and_paint_lifts() {
        let m = Mesh3do { tris: vec![tri(0.0, ""), tri(0.0, "road"), tri(0.0, "road")], textures: vec![], groups: vec![0, 0, 0] };
        let parts = extract(&m, &Opts::default());
        assert_eq!(parts.iter().map(|p| p.pos.len()).sum::<usize>(), 3, "one triangle left");
        assert_eq!(parts[0].tex, "road");
        assert_eq!(parts[0].pos[2], [0.0, 0.0, -4.0]);
        let paint = extract(&Mesh3do { tris: vec![tri(0.0, "")], textures: vec![], groups: vec![0] }, &Opts::default());
        assert!((paint[0].pos[0][1] - 0.02).abs() < 1e-6, "paint is lifted 2 cm");
    }
    #[test]
    fn excluded_textures_are_dropped() {
        let m = Mesh3do { tris: vec![tri(0.0, "ltraymap"), tri(1.0, "kerb")], textures: vec![], groups: vec![0, 0] };
        let parts = extract(&m, &Opts::default());
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].tex, "kerb");
    }
}
