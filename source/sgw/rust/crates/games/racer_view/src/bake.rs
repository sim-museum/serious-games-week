// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::meshbuild::Part;
use crate::track::TrackScene;
use bevy::math::{Mat3, Mat4, Vec3};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct Grade { pub zenith: [f32; 3], pub horizon: [f32; 3], pub suncol: [f32; 3], pub ambsky: [f32; 3], pub sat: f32 }

pub fn track_key(track: &str) -> &str {
    if track.starts_with("spa") { "spa" } else { match track { "nurburg" => "nurburgring", "zandvort" => "zandvoort", t => t } }
}

pub fn cloud(track: &str) -> f32 {
    match track_key(track) { "monza" => 0.42, "watglen" => 0.28, "spa" => 0.50, "nurburgring" => 0.70, "skidpad" | "zandvoort" => 0.18, _ => 1.0 }
}

pub fn grade(track: &str) -> Grade {
    match track_key(track) {
        "monza" => Grade { zenith: [0.40, 0.57, 0.68], horizon: [0.86, 0.89, 0.92], suncol: [1.07, 1.02, 0.90], ambsky: [0.74, 0.83, 0.95], sat: 1.16 },
        "watglen" => Grade { zenith: [0.60, 0.66, 0.74], horizon: [0.80, 0.82, 0.84], suncol: [1.08, 1.02, 0.90], ambsky: [0.82, 0.85, 0.90], sat: 1.12 },
        "spa" => Grade { zenith: [0.40, 0.56, 0.70], horizon: [0.80, 0.85, 0.90], suncol: [1.07, 1.0, 0.86], ambsky: [0.76, 0.83, 0.94], sat: 1.34 },
        "nurburgring" => Grade { zenith: [0.38, 0.48, 0.62], horizon: [0.72, 0.76, 0.80], suncol: [1.02, 1.0, 0.92], ambsky: [0.74, 0.80, 0.90], sat: 1.10 },
        "skidpad" => Grade { zenith: [0.20, 0.42, 0.78], horizon: [0.62, 0.74, 0.88], suncol: [1.0, 1.0, 1.0], ambsky: [0.95, 0.93, 0.86], sat: 1.0 },
        _ => Grade { zenith: [0.66, 0.67, 0.69], horizon: [0.76, 0.765, 0.77], suncol: [1.0, 1.0, 0.98], ambsky: [0.88, 0.89, 0.92], sat: 1.12 },
    }
}

pub const LIGHTDIR: [f32; 3] = [0.4, 1.0, 0.25];

pub fn light(n: [f32; 3], g: &Grade) -> [f32; 3] {
    let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    let n = if nl > 1e-3 { [n[0] / nl, n[1] / nl, n[2] / nl] } else { [0.0, 1.0, 0.0] };
    let l = Vec3::from(LIGHTDIR).normalize();
    let diff = (n[0] * l.x + n[1] * l.y + n[2] * l.z).max(0.0);
    let grd = [0.34f32, 0.36, 0.26];
    let t = 0.5 + 0.5 * n[1];
    let mut o = [0.0; 3];
    for k in 0..3 {
        let amb = (grd[k] + (g.ambsky[k] - grd[k]) * t) * 0.46;
        o[k] = ((amb + diff * 1.15 * g.suncol[k]).max(0.0)).powf(0.94);
    }
    o
}

pub fn srgb_to_linear(c: f32) -> f32 { if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }
pub fn lin3(c: [f32; 3]) -> [f32; 3] { [srgb_to_linear(c[0]), srgb_to_linear(c[1]), srgb_to_linear(c[2])] }

pub const TRACK_ROAD_GAIN: f32 = 0.83;
pub fn light_object(n: [f32; 3]) -> [f32; 3] {
    let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    let n = if nl > 1e-3 { [n[0] / nl, n[1] / nl, n[2] / nl] } else { [0.0, 1.0, 0.0] };
    let l = Vec3::from(LIGHTDIR).normalize();
    let diff = (n[0] * l.x + n[1] * l.y + n[2] * l.z).max(0.0);
    let f = (0.88 + 0.22 * diff) * 1.05;
    [f; 3]
}
pub fn light_track(n: [f32; 3], g: &Grade) -> [f32; 3] {
    let up = light([0.0, 1.0, 0.0], g);
    let f = light(n, g);
    [f[0] / up[0] * TRACK_ROAD_GAIN, f[1] / up[1] * TRACK_ROAD_GAIN, f[2] / up[2] * TRACK_ROAD_GAIN]
}

pub const OBJ_SUFFIX: &str = "#obj";
pub const SEC_SUFFIX: &str = "#sec";

fn tree_bins(parts: &[Part], tags: &mut [Vec<LapTag>], bt: &HashMap<[i32; 3], i32>, len: f64) {
    let key = |p: &[[f32; 3]]| -> [i32; 3] {
        let s = |f: &dyn Fn(&[f32; 3]) -> f64| 100.0 * (f(&p[0]) + f(&p[1]) + f(&p[2]));
        [s(&|v| v[0] as f64).round() as i32, s(&|v| -(v[2] as f64)).round() as i32, s(&|v| v[1] as f64).round() as i32]
    };
    let tree_of = |p: &[[f32; 3]]| -> Option<i32> { let g = *bt.get(&key(p))?; (g & 7 != 0).then_some(g >> 3) };
    let mut pos: HashMap<i32, Vec<f64>> = HashMap::new();
    for (p, tg) in parts.iter().zip(tags.iter()) {
        if p.tex.ends_with(OBJ_SUFFIX) { continue; }
        for (t, tag) in tg.iter().enumerate() {
            if !tag.s1.is_finite() { continue; }
            if let Some(tr) = tree_of(&p.pos[3 * t..3 * t + 3]) { pos.entry(tr).or_default().push(tag.s1 as f64); }
        }
    }
    let tau = 2.0 * std::f64::consts::PI;
    let median: HashMap<i32, f64> = pos.into_iter().map(|(k, s)| {
        let (sn, cs) = s.iter().fold((0.0, 0.0), |a, v| (a.0 + (tau * v / len).sin(), a.1 + (tau * v / len).cos()));
        let m = sn.atan2(cs) * len / tau;
        let mut q: Vec<f64> = s.iter().map(|v| (v - m + len / 2.0).rem_euclid(len) - len / 2.0).collect();
        q.sort_by(|a, b| a.total_cmp(b));
        (k, m + q[(q.len() + 1) / 2 - 1])
    }).collect();
    for (p, tg) in parts.iter().zip(tags.iter_mut()) {
        if p.tex.ends_with(OBJ_SUFFIX) { continue; }
        for (t, tag) in tg.iter_mut().enumerate() {
            let g = bt.get(&key(&p.pos[3 * t..3 * t + 3])).copied().unwrap_or(0);
            if let Some(m) = (g & 7 != 0).then(|| median.get(&(g >> 3))).flatten() { tag.s1 = *m as f32; tag.bands = (g & 7) as u8; }
        }
    }
}

pub fn backdrop_tag(name: &str, tex: &str, m: &Mat4) -> Option<String> {
    let (r, one) = if name.starts_with("tierg") { (500.0, 1) } else if name.starts_with("inhcas") { (1200.0, 0) } else { return None };
    if tex.eq_ignore_ascii_case("grass") { return None; }
    Some(format!("\u{1}{r}:{one}:{:.2}:{:.2}", m.w_axis.x, m.w_axis.z))
}

fn colour(p: &Part, i: usize) -> [f32; 3] { if p.tex.is_empty() { p.col[i] } else { [1.0; 3] } }

pub fn bake_static(t: &TrackScene, g: &Grade) -> Vec<Part> { bake_static_tagged(t, g).0 }

pub const SPRITE_RANK: u16 = 1024;
const OBJ_STRIDE: usize = 16;
const OBJ_LAYERS: u16 = 31;

pub fn object_rank(ntrack: u16, layer: u16, part: usize) -> u16 { ntrack + 1 + layer.min(OBJ_LAYERS) * OBJ_STRIDE as u16 + part.min(OBJ_STRIDE - 1) as u16 }

pub fn track_ranks(t: &TrackScene) -> u16 { ((if t.sec.is_empty() { t.main.len() } else { t.road.len() }) + t.sec.len()) as u16 }

pub fn object_layers(objs: &[crate::track::Placed]) -> Vec<u16> {
    let boxes: Vec<Option<(Vec3, Vec3)>> = objs.iter().map(|o| {
        let m = o.mat4();
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for p in o.parts.iter() { for v in &p.pos { let w = m.transform_point3(Vec3::from(*v)); lo = lo.min(w); hi = hi.max(w); } }
        Some(if lo.x > hi.x { (Vec3::ZERO, Vec3::ZERO) } else { (lo - Vec3::splat(0.05), hi + Vec3::splat(0.05)) })
    }).collect();
    box_levels(&boxes, None, OBJ_LAYERS)
}

pub fn part_levels(objs: &[crate::track::Placed]) -> Vec<Vec<u16>> {
    let layers = object_layers(objs);
    let mut boxes: Vec<Option<(Vec3, Vec3)>> = Vec::new();
    let mut floors: Vec<u16> = Vec::new();
    let mut idx: Vec<Vec<usize>> = Vec::with_capacity(objs.len());
    for o in objs {
        let m = o.mat4();
        let mut v = Vec::with_capacity(o.parts.len());
        for (pi, p) in o.parts.iter().enumerate() {
            floors.push(object_rank(0, layers[idx.len()], pi) - 1);
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for q in &p.pos { let w = m.transform_point3(Vec3::from(*q)); lo = lo.min(w); hi = hi.max(w); }
            v.push(boxes.len());
            boxes.push((lo.x <= hi.x && lo.is_finite() && hi.is_finite()).then(|| (lo - Vec3::splat(0.05), hi + Vec3::splat(0.05))));
        }
        idx.push(v);
    }
    let l = box_levels(&boxes, Some(&floors), PART_LEVELS_MAX);
    idx.into_iter().map(|v| v.into_iter().map(|i| l[i]).collect()).collect()
}
const PART_LEVELS_MAX: u16 = 16384;

fn box_levels(boxes: &[Option<(Vec3, Vec3)>], floors: Option<&[u16]>, cap: u16) -> Vec<u16> {
    const G: f32 = 40.0;
    let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    let mut big: Vec<usize> = Vec::new();
    let mut layer: Vec<u16> = (0..boxes.len()).map(|i| floors.map_or(0, |f| f[i].min(cap))).collect();
    let hit = |a: &(Vec3, Vec3), b: &(Vec3, Vec3)| a.0.cmple(b.1).all() && b.0.cmple(a.1).all();
    for i in 0..boxes.len() {
        let Some((lo, hi)) = boxes[i] else { continue };
        let (x0, x1, z0, z1) = ((lo.x / G).floor() as i32, (hi.x / G).floor() as i32, (lo.z / G).floor() as i32, (hi.z / G).floor() as i32);
        let is_big = (x1 - x0 + 1) as i64 * (z1 - z0 + 1) as i64 > 256;
        let mut l = layer[i];
        let bi = (lo, hi);
        if is_big { for j in 0..i { if let Some(bj) = &boxes[j] { if hit(&bi, bj) { l = l.max(layer[j] + 1); } } } }
        else {
            for &j in &big { if hit(&bi, boxes[j].as_ref().unwrap()) { l = l.max(layer[j] + 1); } }
            for x in x0..=x1 { for z in z0..=z1 { if let Some(v) = grid.get(&(x, z)) { for &j in v { if hit(&bi, boxes[j].as_ref().unwrap()) { l = l.max(layer[j] + 1); } } } } }
        }
        layer[i] = l.min(cap);
        if is_big { big.push(i); } else { for x in x0..=x1 { for z in z0..=z1 { grid.entry((x, z)).or_default().push(i); } } }
    }
    layer
}

pub fn sprite_ranks(pos: &[[f32; 3]], base: u16) -> Vec<u16> {
    let mut seen: HashMap<(u32, u32), u16> = HashMap::new();
    pos.iter().map(|p| { let k = seen.entry((p[0].to_bits(), p[2].to_bits())).or_insert(0); let r = base.saturating_add(*k); *k = k.saturating_add(1); r }).collect()
}

pub fn ties_by_draw() -> bool { std::env::var("RV_TIES").is_ok_and(|v| v == "draw") }

#[derive(Clone, Copy, Debug)]
pub struct LapTag { pub s1: f32, pub s2: f32,
    pub bands: u8,
    pub set: i32 }
const NOTAG: LapTag = LapTag { s1: f32::NAN, s2: f32::NAN, bands: 0, set: -1 };

pub fn bake_static_tagged(t: &TrackScene, _g: &Grade) -> (Vec<Part>, Vec<Vec<LapTag>>) {
    let mut merged: HashMap<String, Part> = HashMap::new();
    let mut tags: HashMap<String, Vec<LapTag>> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    let lap = t.lap.as_ref();
    let tag_of = |x: f32, z: f32| -> LapTag {
        let Some(l) = lap else { return NOTAG };
        let (s1, d1) = l.line.near_d(x as f64, -(z as f64));
        LapTag { s1: s1 as f32, s2: l.line.near2(x as f64, -(z as f64), s1, d1, l.near) as f32, bands: 0, set: -1 }
    };
    let mut add = |src: &Part, rot: Option<Mat4>, bd: Option<String>, otag: LapTag, rank: u16, sec: bool| {
        let key = if rot.is_some() { format!("{}{}{}", src.tex, bd.unwrap_or_default(), OBJ_SUFFIX) } else if sec { format!("{}{}", src.tex, SEC_SUFFIX) } else { src.tex.clone() };
        let e = merged.entry(key.clone()).or_insert_with(|| { order.push(key.clone()); Part { tex: key.clone(), ..Default::default() } });
        if lap.is_some() {
            let tg = tags.entry(key.clone()).or_default();
            for tri in src.pos.chunks_exact(3) {
                tg.push(if rot.is_some() { otag } else {
                    let c = |k: usize| (tri[0][k] + tri[1][k] + tri[2][k]) / 3.0;
                    tag_of(c(0), c(2))
                });
            }
        }
        for i in 0..src.pos.len() {
            let (p, n) = match rot {
                None => (src.pos[i], src.nrm[i]),
                Some(m) => (m.transform_point3(Vec3::from(src.pos[i])).to_array(), Mat3::from_mat4(m).mul_vec3(Vec3::from(src.nrm[i])).to_array()),
            };
            e.pos.push(p);
            e.nrm.push(n);
            e.uv.push(src.uv[i]);
            e.col.push(colour(src, i));
            e.rank.push(rank);
        }
    };
    let split = !t.sec.is_empty();
    let road: &[Part] = if split { &t.road } else { &t.main };
    let ntrack = (road.len() + t.sec.len()) as u16;
    for (i, p) in road.iter().enumerate() { add(p, None, None, NOTAG, if p.tex.to_ascii_lowercase().starts_with("groove") { ntrack } else { i as u16 }, false); }
    for (i, p) in t.sec.iter().enumerate() { add(p, None, None, NOTAG, (road.len() + i) as u16, true); }
    let oranks: Vec<Vec<u16>> = if ties_by_draw() {
        let layers = object_layers(&t.objects);
        t.objects.iter().enumerate().map(|(oi, o)| (0..o.parts.len()).map(|pi| object_rank(ntrack, layers[oi], pi)).collect()).collect()
    } else {
        part_levels(&t.objects).into_iter().map(|v| v.into_iter().map(|l| ntrack.saturating_add(1).saturating_add(l)).collect()).collect()
    };
    if let Some(mx) = oranks.iter().flatten().max() { eprintln!("racer_view: ranks: track 0..={ntrack}, objects up to {mx}"); }
    for (oi, o) in t.objects.iter().enumerate() {
        let m = o.mat4();
        let mut otag = if lap.is_some() && !crate::bake::is_backdrop_name(&o.name) { tag_of(m.w_axis.x, m.w_axis.z) } else { NOTAG };
        otag.set = if o.set <= -2 && !crate::bake::is_backdrop_name(&o.name) { o.set } else { -1 };
        for (pi, p) in o.parts.iter().enumerate() { let bd = backdrop_tag(&o.name, &p.tex, &m); let ot = if bd.is_some() { NOTAG } else { otag }; add(p, Some(m), bd, ot, oranks[oi][pi], false); }
    }
    let parts: Vec<Part> = order.iter().map(|k| merged.remove(k).unwrap()).collect();
    let mut tg: Vec<Vec<LapTag>> = if lap.is_some() { order.iter().map(|k| tags.remove(k).unwrap_or_default()).collect() } else { Vec::new() };
    if let Ok(want) = std::env::var("RV_LAPDBG_TEX") {
        for (p, tgs) in parts.iter().zip(tg.iter()) { if want == "*" || p.tex == want { for (i, tag) in tgs.iter().enumerate() {
            let c = |k: usize| (p.pos[3 * i][k] + p.pos[3 * i + 1][k] + p.pos[3 * i + 2][k]) / 3.0;
            eprintln!("lapdbg {} tri {i} at ({:.0}, {:.0}, {:.0}) s1 {:.0} s2 {:.0} set {} bands {}", p.tex, c(0), c(1), c(2), tag.s1, tag.s2, tag.set, tag.bands); if std::env::var_os("RV_LAPDBG_V").is_some() { eprintln!("lapv {} {i} {:?} {:?} {:?} uv {:?} col {:?} {:?} {:?} nrm {:?} {:?} {:?}", p.tex, p.pos[3*i], p.pos[3*i+1], p.pos[3*i+2], p.uv[3*i], p.col[3*i], p.col[3*i+1], p.col[3*i+2], p.nrm[3*i], p.nrm[3*i+1], p.nrm[3*i+2]); } } } }
    }
    if let (Some(l), Some(bt)) = (lap, t.bandtag.as_ref().filter(|_| std::env::var("RV_LAPWIN_TREES").map_or(true, |v| v != "0"))) {
        if l.bands { tree_bins(&parts, &mut tg, bt, l.len()); }
    }
    (parts, tg)
}

pub fn is_backdrop_name(name: &str) -> bool { name.starts_with("tierg") || name.starts_with("inhcas") }

pub fn chunk_lap(parts: Vec<Part>, tags: &[Vec<LapTag>], cell: f32, lap: Option<&racer_glue::lapwin::LapWin>) -> (Vec<Part>, Vec<i32>) {
    let Some(lw) = lap.filter(|_| tags.len() == parts.len()) else { let c = chunk(parts, cell); let n = c.len(); return (c, vec![-1; n]); };
    let (mut out, mut bins) = (Vec::new(), Vec::new());
    for (p, tg) in parts.into_iter().zip(tags) {
        let mut cells: HashMap<(i32, i32, i32), Part> = HashMap::new();
        let mut seen: std::collections::HashSet<[u32; 9]> = Default::default();
        for t in 0..p.pos.len() / 3 {
            let r = 3 * t..3 * t + 3;
            let (cx, cz) = ((p.pos[r.start][0] + p.pos[r.start + 1][0] + p.pos[r.start + 2][0]) / 3.0, (p.pos[r.start][2] + p.pos[r.start + 1][2] + p.pos[r.start + 2][2]) / 3.0);
            let (kx, kz) = ((cx / cell).floor() as i32, (cz / cell).floor() as i32);
            let tag = tg.get(t).copied().unwrap_or(NOTAG);
            let mut bs: Vec<i32> = Vec::new();
            if tag.set <= -2 { bs.push(tag.set); }
            else if tag.bands != 0 && tag.s1.is_finite() {
                let key9: [u32; 9] = std::array::from_fn(|j| p.pos[3 * t + j / 3][j % 3].to_bits());
                if tag.bands.count_ones() > 1 && !seen.insert(key9) { continue; }
                for band in 1..=3i32 {
                    if tag.bands & (1 << (band - 1)) == 0 { continue; }
                    bs.push(band * racer_glue::lapwin::BAND_KEY + lw.bin_of(tag.s1 as f64));
                    if tag.s2.is_finite() { bs.push(band * racer_glue::lapwin::BAND_KEY + lw.bin_of(tag.s2 as f64)); }
                }
                bs.dedup();
            } else {
                if tag.s1.is_finite() { bs.push(lw.bin_of(tag.s1 as f64)); } else { bs.push(-1); }
                if tag.s2.is_finite() { let b2 = lw.bin_of(tag.s2 as f64); if !bs.contains(&b2) { bs.push(b2); } }
            }
            for b in bs {
                let e = cells.entry((kx, kz, b)).or_insert_with(|| Part { tex: p.tex.clone(), ..Default::default() });
                for i in r.clone() { e.pos.push(p.pos[i]); e.nrm.push(p.nrm[i]); e.uv.push(p.uv[i]); e.col.push(p.col[i]); e.rank.push(p.rank.get(i).copied().unwrap_or(0)); }
            }
        }
        let mut v: Vec<((i32, i32, i32), Part)> = cells.into_iter().collect();
        v.sort_by_key(|e| e.0);
        for (k, part) in v { bins.push(k.2); out.push(part); }
    }
    (out, bins)
}

pub fn chunk(parts: Vec<Part>, cell: f32) -> Vec<Part> {
    let mut out = Vec::new();
    for p in parts {
        let mut cells: HashMap<(i32, i32), Part> = HashMap::new();
        for t in 0..p.pos.len() / 3 {
            let r = 3 * t..3 * t + 3;
            let (cx, cz) = ((p.pos[r.start][0] + p.pos[r.start + 1][0] + p.pos[r.start + 2][0]) / 3.0, (p.pos[r.start][2] + p.pos[r.start + 1][2] + p.pos[r.start + 2][2]) / 3.0);
            let e = cells.entry(((cx / cell).floor() as i32, (cz / cell).floor() as i32)).or_insert_with(|| Part { tex: p.tex.clone(), ..Default::default() });
            for i in r { e.pos.push(p.pos[i]); e.nrm.push(p.nrm[i]); e.uv.push(p.uv[i]); e.col.push(p.col[i]); e.rank.push(p.rank.get(i).copied().unwrap_or(0)); }
        }
        let mut v: Vec<((i32, i32), Part)> = cells.into_iter().collect();
        v.sort_by_key(|e| e.0);
        out.extend(v.into_iter().map(|e| e.1));
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn overlapping_objects_layer_in_placement_order_and_distant_ones_stay_at_zero() {
        use crate::track::Placed;
        let tri = |x: f32| Part { tex: "t".into(), pos: vec![[x, 0.0, 0.0], [x + 2.0, 0.0, 0.0], [x, 2.0, 0.0]], nrm: vec![[0.0; 3]; 3], uv: vec![[0.0; 2]; 3], col: vec![[1.0; 3]; 3], ..Default::default() };
        let id = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let at = |x: f32| Placed { name: "o".into(), parts: std::rc::Rc::new(vec![tri(x)]), m: id, set: -1 };
        let l = object_layers(&[at(0.0), at(1.0), at(0.5), at(500.0)]);
        assert_eq!(l, vec![0, 1, 2, 0]);
        assert!(object_rank(10, 2, 3) > object_rank(10, 1, 15) && object_rank(10, 0, 0) > 10);
    }
    #[test]
    fn part_levels_order_overlapping_parts_in_draw_order_past_the_old_clamps() {
        use crate::track::Placed;
        use super::*;
        let tri = |x: f32| Part { tex: "t".into(), pos: vec![[x, 0.0, 0.0], [x + 2.0, 0.0, 0.0], [x, 2.0, 0.0]], nrm: vec![[0.0; 3]; 3], uv: vec![[0.0; 2]; 3], col: vec![[1.0; 3]; 3], ..Default::default() };
        let id = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let many = Placed { name: "o".into(), parts: std::rc::Rc::new((0..40).map(|_| tri(0.0)).collect()), m: id, set: -1 };
        let over = Placed { name: "o".into(), parts: std::rc::Rc::new(vec![tri(1.0), Part::default()]), m: id, set: -1 };
        let far = Placed { name: "o".into(), parts: std::rc::Rc::new(vec![tri(500.0)]), m: id, set: -1 };
        let l = part_levels(&[many, over, far]);
        assert_eq!(l[0], (0..40).collect::<Vec<u16>>());
        assert_eq!(l[1], vec![40, 17]);
        assert_eq!(l[2], vec![0]);
        assert_eq!(sprite_ranks(&[[1.0, 0.0, 2.0], [5.0, 0.0, 2.0], [1.0, 3.0, 2.0], [1.0, 0.0, 2.0]], 900), vec![900, 900, 901, 902]);
    }
    #[test]
    fn chunks_keep_every_triangle_and_stay_within_their_cell() {
        let tri = |x: f32, z: f32| [[x, 0.0, z], [x + 1.0, 0.0, z], [x, 0.0, z + 1.0]];
        let mut p = Part { tex: "t".into(), ..Default::default() };
        for (x, z) in [(10.0, 10.0), (20.0, 30.0), (450.0, 10.0), (-30.0, 900.0), (455.0, 12.0)] {
            for v in tri(x, z) { p.pos.push(v); p.nrm.push([0.0, 1.0, 0.0]); p.uv.push([0.0, 0.0]); p.col.push([1.0; 3]); }
        }
        let c = super::chunk(vec![p], 400.0);
        assert_eq!(c.len(), 3);
        assert_eq!(c.iter().map(|p| p.pos.len()).sum::<usize>(), 15);
        assert!(c.iter().all(|p| p.tex == "t" && p.pos.len() == p.col.len() && p.pos.len() % 3 == 0));
    }

    use super::*;
    #[test]
    fn lap_chunks_split_cells_by_bin_copy_a_second_leg_and_keep_untagged_parts_whole() {
        let pos: Vec<[f64; 3]> = (0..100).map(|i| [i as f64 * 100.0, 0.0, 0.0]).collect();
        let ld: Vec<f64> = (0..100).map(|i| i as f64 * 100.0).collect();
        let lw = racer_glue::lapwin::LapWin::new("monza", racer_glue::lapwin::LapLine::new(&pos, &ld, 10_000.0), &[]).unwrap();
        let tri = |x: f32| [[x, 0.0, 0.0], [x + 1.0, 0.0, 0.0], [x, 0.0, 1.0]];
        let mut p = Part { tex: "t".into(), ..Default::default() };
        let mut tags = Vec::new();
        for (x, s1, s2, set) in [(10.0f32, 250.0f32, f32::NAN, -1), (20.0, 550.0, 4050.0, -1), (30.0, f32::NAN, f32::NAN, -1), (40.0, 0.0, f32::NAN, -2)] {
            for v in tri(x) { p.pos.push(v); p.nrm.push([0.0, 1.0, 0.0]); p.uv.push([0.0, 0.0]); p.col.push([1.0; 3]); }
            tags.push(LapTag { s1, s2, bands: 0, set });
        }
        let (parts, bins) = chunk_lap(vec![p], &[tags], 400.0, Some(&lw));
        assert_eq!(parts.iter().map(|p| p.pos.len() / 3).sum::<usize>(), 5, "one triangle is in two bins");
        let mut b = bins.clone(); b.sort();
        assert_eq!(b, vec![-2, -1, 2, 5, 40]);
        assert!(parts.iter().all(|p| p.pos.len() == 3 || p.pos.len() == 0 || p.pos.len() % 3 == 0));
        let (plain, pb) = chunk_lap(vec![Part { tex: "t".into(), pos: tri(1.0).to_vec(), nrm: vec![[0.0; 3]; 3], uv: vec![[0.0; 2]; 3], col: vec![[1.0; 3]; 3], ..Default::default() }], &[], 400.0, None);
        assert_eq!((plain.len(), pb), (1, vec![-1]));
    }
    #[test]
    fn sun_facing_surfaces_are_brighter_than_the_shaded_side() {
        let g = grade("monza");
        let up = light([0.0, 1.0, 0.0], &g);
        let away = light([-0.4, -1.0, -0.25], &g);
        assert!(up[1] > away[1] + 0.5, "{up:?} {away:?}");
        assert!(away[1] > 0.0, "ambient fill never goes black");
    }
    #[test]
    fn linear_conversion_round_trips_black_and_white() {
        assert_eq!(srgb_to_linear(0.0), 0.0);
        assert!((srgb_to_linear(1.0) - 1.0).abs() < 1e-6);
    }
}

pub mod surface {
    pub fn is_road(lt: &str) -> bool {
        lt.contains("asp") || lt.starts_with("groove") || lt.starts_with("curb") || lt.starts_with("kerb") || matches!(lt, "sline" | "sgrid" | "start")
            || lt.starts_with("atog") || lt.starts_with("a_l_g") || lt == "concrete" || lt.starts_with("borcem") || lt == "asfa" || lt == "griline"
    }
    pub fn is_veg_name(lt: &str) -> bool { lt.contains("gras") || lt.starts_with("bank") || lt.contains("verge") || lt.contains("field") || lt.contains("wiese") }
    fn mean_rgb(t: &crate::mip::Rgba) -> Option<[f32; 3]> {
        let n = t.w as usize * t.h as usize;
        if n == 0 || t.px.len() < 4 * n { return None; }
        let (mut s, mut c) = ([0.0f64; 3], 0u32);
        let mut i = 0;
        while i < n { let p = &t.px[4 * i..4 * i + 4]; if p[3] >= 0x80 { for k in 0..3 { s[k] += p[k] as f64; } c += 1; } i += (n / 4096).max(1); }
        if c == 0 { None } else { Some([(s[0] / c as f64) as f32, (s[1] / c as f64) as f32, (s[2] / c as f64) as f32]) }
    }
    pub fn is_veg_tex(t: &crate::mip::Rgba) -> bool { mean_rgb(t).map_or(false, |m| m[1] > m[2] + 15.0 && m[1] >= m[0] - 10.0) }
    pub fn is_foliage_tex(t: &crate::mip::Rgba) -> bool { mean_rgb(t).map_or(false, |m| m[1] >= m[0] + 10.0 && m[1] >= m[2]) }
    fn monza_surf(lt: &str) -> u8 {
        if lt.starts_with("trrow") || lt.starts_with("asp") { 0 }
        else if lt.starts_with("armco") || lt.starts_with("yarmc") || lt.starts_with("brdgarm") || lt.starts_with("brdgfen") { 1 }
        else if lt.len() >= 3 && lt.as_bytes()[0] == b's' && lt.as_bytes()[1].is_ascii_digit() && lt.as_bytes()[2].is_ascii_digit() { 2 }
        else { 3 }
    }
    pub fn track_grade(track: &str, lt: &str, veg_tex: bool) -> (f32, f32) {
        let veg = is_veg_name(lt) || veg_tex;
        let track = super::track_key(track);
        let monza = track == "monza";
        let gg = if is_road(lt) { if monza { 1.0 } else { 0.72 } } else if veg { 0.81 } else { 1.0 };
        if monza {
            let (b, a) = match monza_surf(lt) { 0 => (0.51, 0.12), 1 => (1.05, 0.55), 2 => (0.55, 0.22), _ => (0.72, 0.34) };
            (b * gg, a * gg)
        } else {
            let (tb, ta) = if track == "nurburgring" { (1.25, 1.4) } else { (1.0, 1.0) };
            (0.72 * gg * tb, 0.34 * gg * ta)
        }
    }
    pub fn foliage_grade(track: &str) -> (f32, f32) {
        let track = super::track_key(track);
        let (tb, ta) = if track == "nurburgring" { (1.25, 1.4) } else { (1.0, 1.0) };
        (0.72 * 0.81 * tb, 0.34 * 0.81 * ta)
    }
}
