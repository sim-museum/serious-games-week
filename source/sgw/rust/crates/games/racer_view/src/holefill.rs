// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::meshbuild::Part;
use std::collections::{HashMap, HashSet};

const NEAR: f64 = 10.0;
const STEP: f64 = 2.0;
const REACH: f64 = 6.0;
const SINK: f64 = 0.05;
const BUCKET: f64 = 6.0;

fn is_road(lt: &str) -> bool { racer_glue::build::road_tex(lt) }
fn is_ground(lt: &str) -> bool {
    ["gr", "grass", "dirt", "drt", "edge", "bank", "earth", "sand", "gravel", "field", "meadow"].iter().any(|k| lt.contains(k)) && !is_road(lt)
}

struct TriIndex { tris: Vec<[f32; 9]>, part: Vec<usize>, b: HashMap<(i32, i32), Vec<u32>> }

impl TriIndex {
    fn new(parts: &[Part]) -> TriIndex {
        let (mut tris, mut part, mut b) = (Vec::new(), Vec::new(), HashMap::<(i32, i32), Vec<u32>>::new());
        for (pi, p) in parts.iter().enumerate() {
            for t in p.pos.chunks_exact(3) {
                let tr = [t[0][0], t[0][1], t[0][2], t[1][0], t[1][1], t[1][2], t[2][0], t[2][1], t[2][2]];
                let (ax, ay, az) = (tr[3] - tr[0], tr[4] - tr[1], tr[5] - tr[2]);
                let (bx, by, bz) = (tr[6] - tr[0], tr[7] - tr[1], tr[8] - tr[2]);
                let nx = ay * bz - az * by; let ny = az * bx - ax * bz; let nz = ax * by - ay * bx;
                let nn = (nx * nx + ny * ny + nz * nz).sqrt();
                if !(nn > 1e-9 && ny.abs() / nn > 0.3) { continue; }
                let i = tris.len() as u32;
                tris.push(tr); part.push(pi);
                let xs = [tr[0], tr[3], tr[6]]; let zs = [tr[2], tr[5], tr[8]];
                let f = |v: f32| (v as f64 / BUCKET).floor() as i32;
                let (x0, x1) = (f(xs.iter().cloned().fold(f32::MAX, f32::min)), f(xs.iter().cloned().fold(f32::MIN, f32::max)));
                let (z0, z1) = (f(zs.iter().cloned().fold(f32::MAX, f32::min)), f(zs.iter().cloned().fold(f32::MIN, f32::max)));
                for cx in x0..=x1 { for cz in z0..=z1 { b.entry((cx, cz)).or_default().push(i); } }
            }
        }
        TriIndex { tris, part, b }
    }
    fn column(&self, x: f64, z: f64) -> Vec<(f64, usize)> {
        let mut out = Vec::new();
        let Some(l) = self.b.get(&((x / BUCKET).floor() as i32, (z / BUCKET).floor() as i32)) else { return out };
        for &i in l {
            let t = &self.tris[i as usize];
            let t: [f64; 9] = std::array::from_fn(|k| t[k] as f64);
            let den = (t[5] - t[8]) * (t[0] - t[6]) + (t[6] - t[3]) * (t[2] - t[8]);
            if den.abs() < 1e-12 { continue; }
            let l1 = ((t[5] - t[8]) * (x - t[6]) + (t[6] - t[3]) * (z - t[8])) / den;
            let l2 = ((t[8] - t[2]) * (x - t[6]) + (t[0] - t[6]) * (z - t[8])) / den;
            if !(l1 >= -1e-4 && l2 >= -1e-4 && l1 + l2 <= 1.0 + 1e-4) { continue; }
            out.push((l1 * t[1] + l2 * t[4] + (1.0 - l1 - l2) * t[7], self.part[i as usize]));
        }
        out
    }
}

fn tile_of(src: &Part) -> f64 {
    if src.pos.len() < 3 { return 8.0; }
    let l = ((src.pos[1][0] - src.pos[0][0]) as f64).hypot((src.pos[1][2] - src.pos[0][2]) as f64);
    let u = ((src.uv[1][0] - src.uv[0][0]) as f64).hypot((src.uv[1][1] - src.uv[0][1]) as f64);
    if l > 1e-3 && u > 1e-4 { l / u } else { 8.0 }
}

fn top_vote(v: &HashMap<usize, u32>) -> Option<usize> {
    v.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map(|(k, _)| *k)
}

fn min_h(c: &[(f64, usize)]) -> f64 { c.iter().map(|x| x.0).fold(f64::INFINITY, f64::min) }

pub fn holefill_parts(parts: &[Part]) -> (Vec<Part>, usize) {
    let ix = TriIndex::new(parts);
    let lt: Vec<String> = parts.iter().map(|p| p.tex.to_lowercase()).collect();
    let road_p: Vec<bool> = lt.iter().map(|t| is_road(t)).collect();
    let ground_p: Vec<bool> = lt.iter().map(|t| is_ground(t)).collect();
    let nr = (NEAR / STEP).ceil() as i32;
    let mut vcells: HashSet<(i32, i32)> = HashSet::new();
    for (pi, p) in parts.iter().enumerate() {
        if !road_p[pi] { continue; }
        for v in &p.pos { vcells.insert(((v[0] as f64 / STEP).round_ties_even() as i32, (v[2] as f64 / STEP).round_ties_even() as i32)); }
    }
    let mut cand: HashSet<(i32, i32)> = HashSet::with_capacity(vcells.len() * 8);
    for c in &vcells { for dx in -nr..=nr { for dz in -nr..=nr { cand.insert((c.0 + dx, c.1 + dz)); } } }
    let mut holes0: Vec<(i32, i32)> = cand.iter().copied().filter(|c| ix.column(STEP * c.0 as f64, STEP * c.1 as f64).is_empty()).collect();
    if holes0.is_empty() { return (vec![], 0); }
    holes0.sort();
    let holeset: HashSet<(i32, i32)> = holes0.iter().copied().collect();
    let on_road = |c: (i32, i32)| ix.column(STEP * c.0 as f64, STEP * c.1 as f64).iter().any(|h| road_p[h.1]);
    let mut ring: HashSet<(i32, i32)> = HashSet::new();
    for c in &holes0 { for dx in -1..=1 { for dz in -1..=1 { ring.insert((c.0 + dx, c.1 + dz)); } } }
    let mut roadcells: HashSet<(i32, i32)> = ring.iter().copied().filter(|q| !holeset.contains(q) && on_road(*q)).collect();
    let mut extra: Vec<(i32, i32)> = Vec::new();
    for &c in &cand {
        if ring.contains(&c) || holeset.contains(&c) { continue; }
        if !on_road(c) { continue; }
        let open = [(0, 0), (1, 0), (1, 1), (0, 1)].iter().any(|o| ix.column(STEP * (c.0 + o.0) as f64 - 0.5 * STEP, STEP * (c.1 + o.1) as f64 - 0.5 * STEP).is_empty());
        if open { extra.push(c); }
    }
    for c in extra { ring.insert(c); roadcells.insert(c); }
    let mut holes: Vec<(i32, i32)> = ring.iter().copied().collect();
    holes.sort_by_key(|c| (if roadcells.contains(c) { 0 } else { 1 }, c.0, c.1));
    let ground_at = |x: f64, z: f64| -> Option<(f64, usize)> {
        let mut best: Option<(f64, usize)> = None;
        for (h, pi) in ix.column(x, z) { if !ground_p[pi] { continue; } if best.map_or(true, |b| h < b.0) { best = Some((h, pi)); } }
        best
    };
    let rr = (REACH / STEP).ceil() as i32;
    let mut cornerh: HashMap<(i32, i32), f64> = HashMap::new();
    let mut cornerp: HashMap<(i32, i32), usize> = HashMap::new();
    let cpos = |ci: i32| STEP * (ci as f64 - 0.5);
    let mut corner = |ci: i32, cj: i32, cornerh: &mut HashMap<(i32, i32), f64>, cornerp: &mut HashMap<(i32, i32), usize>| -> f64 {
        if let Some(&h) = cornerh.get(&(ci, cj)) { return h; }
        let col0 = ix.column(cpos(ci), cpos(cj));
        if !col0.is_empty() {
            if let Some(g) = ground_at(cpos(ci), cpos(cj)) { cornerp.insert((ci, cj), g.1); }
            let h = min_h(&col0); cornerh.insert((ci, cj), h); return h;
        }
        let (mut hs, mut votes): (Vec<f64>, HashMap<usize, u32>) = (Vec::new(), HashMap::new());
        for d in 1..=rr {
            for dx in -d..=d { for dz in -d..=d {
                if dx.abs().max(dz.abs()) != d { continue; }
                let q = (ci + dx, cj + dz);
                if holeset.contains(&q) { continue; }
                let Some(g) = ground_at(cpos(q.0), cpos(q.1)) else { continue };
                hs.push(g.0); *votes.entry(g.1).or_default() += 1;
            } }
            if hs.len() >= 3 { break; }
        }
        hs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let h = if hs.is_empty() { f64::NAN } else { hs[(hs.len() + 1) / 2 - 1] };
        cornerh.insert((ci, cj), h);
        if let Some(p) = top_vote(&votes) { cornerp.insert((ci, cj), p); }
        h
    };
    let mut byp: std::collections::BTreeMap<usize, Vec<([f32; 3], [f32; 2])>> = Default::default();
    let mut nq = 0usize;
    let mut sharedh: HashMap<(i32, i32), f64> = HashMap::new();
    for &(ci, cj) in &holes {
        let cs = [(ci, cj), (ci + 1, cj), (ci + 1, cj + 1), (ci, cj + 1)];
        let mut hs: [f64; 4] = if roadcells.contains(&(ci, cj)) {
            let h0 = min_h(&ix.column(STEP * ci as f64, STEP * cj as f64));
            std::array::from_fn(|k| { let cc = ix.column(cpos(cs[k].0), cpos(cs[k].1)); if cc.is_empty() { h0 } else { min_h(&cc) } })
        } else {
            let mut h = [0.0; 4];
            for k in 0..4 { h[k] = corner(cs[k].0, cs[k].1, &mut cornerh, &mut cornerp); }
            h
        };
        if hs.iter().all(|h| h.is_nan()) {
            'o: for d in 1..=3i32 { for dx in -d..=d { for dz in -d..=d {
                if dx.abs().max(dz.abs()) != d { continue; }
                let h = cornerh.get(&(ci + dx, cj + dz)).copied().unwrap_or(f64::NAN);
                if !h.is_nan() { hs = [h; 4]; break 'o; }
            } } }
        }
        if hs.iter().any(|h| h.is_nan()) && !hs.iter().all(|h| h.is_nan()) {
            let (s, n) = hs.iter().filter(|h| !h.is_nan()).fold((0.0, 0), |a, h| (a.0 + h, a.1 + 1));
            let m = s / n as f64; for h in hs.iter_mut() { if h.is_nan() { *h = m; } }
        }
        if hs.iter().any(|h| h.is_nan()) { continue; }
        for k in 0..4 { match sharedh.get(&cs[k]) { Some(&h) => hs[k] = h, None => { sharedh.insert(cs[k], hs[k]); } } }
        let mut pv: HashMap<usize, u32> = HashMap::new();
        for c in &cs { if let Some(&p) = cornerp.get(c) { *pv.entry(p).or_default() += 1; } }
        if pv.is_empty() {
            'o2: for d in 1..=3i32 { for dx in -d..=d { for dz in -d..=d {
                if dx.abs().max(dz.abs()) != d { continue; }
                if let Some(&p) = cornerp.get(&(ci + dx, cj + dz)) { *pv.entry(p).or_default() += 1; }
                if !pv.is_empty() { break 'o2; }
            } } }
        }
        let Some(pi) = top_vote(&pv) else { continue };
        let tile = tile_of(&parts[pi]);
        let pts: Vec<(f32, f32, f32)> = (0..4).map(|k| (cpos(cs[k].0) as f32, (hs[k] - SINK) as f32, cpos(cs[k].1) as f32)).collect();
        let out = byp.entry(pi).or_default();
        for tri in [(0usize, 2usize, 1usize), (0, 3, 2)] {
            for k in [tri.0, tri.1, tri.2] { let (x, y, z) = pts[k]; out.push(([x, y, z], [(x as f64 / tile) as f32, (z as f64 / tile) as f32])); }
        }
        nq += 1;
    }
    let parts_out = byp.into_iter().map(|(pi, v)| {
        let src = &parts[pi];
        let col = src.col.first().copied().unwrap_or([1.0; 3]);
        Part { tex: src.tex.clone(), pos: v.iter().map(|x| x.0).collect(), nrm: vec![[0.0, 1.0, 0.0]; v.len()], uv: v.iter().map(|x| x.1).collect(), col: vec![col; v.len()], rank: vec![] }
    }).collect();
    (parts_out, nq)
}

pub fn sec_floors_up(sec: &mut [Part], ground: &[Part], road: &[Part], sign: f32) -> usize {
    const FLAT: f64 = std::f64::consts::FRAC_1_SQRT_2;
    const DY: f64 = 3.0;
    const FLOOR_SINK: f32 = 0.2;
    const ROOF: f64 = 1.5;
    const ROOF_REACH: f64 = 15.0;
    if sign == 0.0 { return 0; }
    let ny_of = |t: &[[f32; 3]]| -> (f64, f64) {
        let a: [f64; 3] = std::array::from_fn(|k| (t[1][k] - t[0][k]) as f64);
        let b: [f64; 3] = std::array::from_fn(|k| (t[2][k] - t[0][k]) as f64);
        let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        (n[1], (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt())
    };
    let hidden_floor = |t: &[[f32; 3]]| { let (ny, nn) = ny_of(t); nn > 1e-9 && (ny / nn).abs() > FLAT && (ny > 0.0) == (sign > 0.0) };
    let mut cover: Vec<Part> = ground.to_vec();
    for p in sec.iter() {
        let mut q = Part { tex: p.tex.clone(), ..Default::default() };
        for t in p.pos.chunks_exact(3) { if !hidden_floor(t) { q.pos.extend_from_slice(t); } }
        if !q.pos.is_empty() { cover.push(q); }
    }
    let ix = TriIndex::new(&cover);
    let mut roadh: HashMap<(i32, i32), Vec<[f64; 3]>> = HashMap::new();
    for p in road { for v in &p.pos { roadh.entry(((v[0] / 20.0).floor() as i32, (v[2] / 20.0).floor() as i32)).or_default().push([v[0] as f64, v[1] as f64, v[2] as f64]); } }
    let road_y = |x: f64, z: f64| -> Option<f64> {
        let (cx, cz) = ((x / 20.0).floor() as i32, (z / 20.0).floor() as i32);
        let mut best: Option<(f64, f64)> = None;
        for dx in -2..=2 { for dz in -2..=2 { for v in roadh.get(&(cx + dx, cz + dz)).into_iter().flatten() {
            let d = (v[0] - x).powi(2) + (v[2] - z).powi(2);
            if best.is_none_or(|b| d < b.0) { best = Some((d, v[1])); }
        } } }
        best.map(|b| b.1)
    };
    let covered = |x: f64, y: f64, z: f64| ix.column(x, z).iter().any(|h| (h.0 - y).abs() < DY);
    let mut n = 0;
    for p in sec.iter_mut() {
        for t in 0..p.pos.len() / 3 {
            let r = 3 * t..3 * t + 3;
            if !hidden_floor(&p.pos[r.clone()]) { continue; }
            let v: Vec<[f64; 3]> = p.pos[r.clone()].iter().map(|q| [q[0] as f64, q[1] as f64, q[2] as f64]).collect();
            let c: [f64; 3] = std::array::from_fn(|k| (v[0][k] + v[1][k] + v[2][k]) / 3.0);
            let samples: Vec<[f64; 3]> = std::iter::once(c).chain(v.iter().map(|q| std::array::from_fn(|k| c[k] + 2.0 / 3.0 * (q[k] - c[k])))).collect();
            let open = samples.iter().any(|s| !covered(s[0], s[1], s[2]));
            if !open { continue; }
            let under = |s: &[f64; 3]| ix.column(s[0], s[2]).iter().map(|h| s[1] - h.0).filter(|d| *d > 0.05 && *d < ROOF_REACH).fold(None, |m: Option<f64>, d| Some(m.map_or(d, |m| m.min(d))));
            if under(&samples[0]).is_some_and(|d| d > ROOF) { continue; }
            if !p.tex.to_ascii_lowercase().starts_with("grass") && road_y(c[0], c[2]).is_some_and(|y| c[1] - y > ROOF) { continue; }
            let sink = samples.iter().filter_map(|s| under(s)).filter(|d| *d < DY).fold(0.0f64, f64::max) as f32 + FLOOR_SINK;
            let (a, b) = (3 * t + 1, 3 * t + 2);
            p.pos.swap(a, b); p.nrm.swap(a, b); p.uv.swap(a, b); p.col.swap(a, b);
            if p.rank.len() == p.pos.len() { p.rank.swap(a, b); }
            for i in r { for k in 0..3 { p.nrm[i][k] = -p.nrm[i][k]; } p.pos[i][1] -= sink; }
            n += 1;
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    fn part(tex: &str, tris: &[[[f32; 3]; 3]]) -> Part {
        let pos: Vec<[f32; 3]> = tris.iter().flat_map(|t| t.iter().copied()).collect();
        let n = pos.len();
        Part { tex: tex.into(), pos, nrm: vec![[0.0, -1.0, 0.0]; n], uv: (0..n).map(|i| [i as f32, 0.0]).collect(), col: vec![[1.0; 3]; n], rank: vec![] }
    }
    fn ny(p: &Part, t: usize) -> f32 {
        let (a, b, c) = (p.pos[3 * t], p.pos[3 * t + 1], p.pos[3 * t + 2]);
        let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        u[2] * v[0] - u[0] * v[2]
    }
    const UP: [[f32; 3]; 3] = [[0.0, 0.0, 0.0], [0.0, 0.0, 10.0], [10.0, 0.0, 0.0]];

    #[test]
    fn a_flat_section_face_hidden_from_above_over_open_ground_is_turned_up() {
        let mut sec = vec![part("concret2", &[UP])];
        assert!(ny(&sec[0], 0) > 0.0);
        assert_eq!(sec_floors_up(&mut sec, &[], &[], 1.0), 1);
        assert!(ny(&sec[0], 0) < 0.0, "the winding is reversed");
        assert!(sec[0].nrm.iter().all(|n| n[1] == 1.0), "the normals are reversed with it");
        assert_eq!(sec[0].uv[1], [2.0, 0.0], "the corners keep their own texture coordinates");
        assert!(sec[0].pos.iter().all(|v| (v[1] + 0.2).abs() < 1e-6), "set 0.2 m down, under any ground drawn there");
        let mut sec = vec![part("concret2", &[UP])];
        assert_eq!(sec_floors_up(&mut sec, &[], &[], -1.0), 0);
        assert_eq!(sec_floors_up(&mut sec, &[], &[], 0.0), 0);
    }

    #[test]
    fn a_roof_over_ground_stays_and_a_face_over_some_grass_sinks_under_it() {
        let ground = part("Grass", &[[[-5.0, -5.0, -5.0], [-5.0, -5.0, 30.0], [30.0, -5.0, -5.0]]]);
        let mut sec = vec![part("pitside2", &[UP])];
        assert_eq!(sec_floors_up(&mut sec, &[ground], &[], 1.0), 0);
        let patch = part("Grass", &[[[2.0, -0.5, 2.0], [2.0, -0.5, 5.0], [5.0, -0.5, 2.0]]]);
        let mut sec = vec![part("concret2", &[UP])];
        assert_eq!(sec_floors_up(&mut sec, &[patch], &[], 1.0), 1);
        assert!(sec[0].pos.iter().all(|v| (v[1] + 0.7).abs() < 1e-4), "{:?}", sec[0].pos);
        let road = part("Asphalt", &[[[20.0, -3.0, 0.0], [20.0, -3.0, 10.0], [30.0, -3.0, 0.0]]]);
        let mut sec = vec![part("pitside2", &[UP])];
        assert_eq!(sec_floors_up(&mut sec, &[], std::slice::from_ref(&road), 1.0), 0);
        let mut sec = vec![part("grass", &[UP])];
        assert_eq!(sec_floors_up(&mut sec, &[], std::slice::from_ref(&road), 1.0), 1);
    }

    #[test]
    fn faces_that_show_walls_and_covered_floors_are_left_alone() {
        let down = [UP[0], UP[2], UP[1]];
        let wall = [[0.0, 0.0, 0.0], [0.0, 5.0, 0.0], [10.0, 0.0, 0.0]];
        let mut sec = vec![part("grass", &[down, wall])];
        let before = sec[0].pos.clone();
        assert_eq!(sec_floors_up(&mut sec, &[], &[], 1.0), 0);
        assert_eq!(sec[0].pos, before);
        let ground = part("Grass", &[[[-5.0, -1.0, -5.0], [-5.0, -1.0, 30.0], [30.0, -1.0, -5.0]]]);
        let mut sec = vec![part("concret2", &[UP])];
        assert_eq!(sec_floors_up(&mut sec, &[ground], &[], 1.0), 0);
        let bridge = part("Asphalt", &[[[-5.0, 10.0, -5.0], [-5.0, 10.0, 30.0], [30.0, 10.0, -5.0]]]);
        let mut sec = vec![part("concret2", &[UP])];
        assert_eq!(sec_floors_up(&mut sec, &[bridge], &[], 1.0), 1);
        let mut sec = vec![part("concret2", &[UP]), part("grass", &[[[-5.0, 0.5, -5.0], [30.0, 0.5, -5.0], [-5.0, 0.5, 30.0]]])];
        assert_eq!(sec_floors_up(&mut sec, &[], &[], 1.0), 0);
    }
}
