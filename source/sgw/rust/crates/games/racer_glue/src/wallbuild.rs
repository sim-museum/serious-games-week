// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::classic::ClassicWalls;
use crate::classicwall::{Strip, WallTable};
use racer_data::trackbuild::MeshTri;
use racer_data::trihat::TriangleHAT;
use std::collections::{HashMap, HashSet};

const TRK: f64 = 19685.03937;
const NF: usize = 10;
pub const HMIN: f64 = 0.25;
pub const PEN: f64 = 0.3;
const REG: f64 = 2.0;
const ROADREG_WIDE: f64 = 3.0;

fn i32at(b: &[u8], o: usize) -> i32 { i32::from_le_bytes(b[o..o + 4].try_into().unwrap()) }

pub fn read_walls(b: &[u8]) -> Result<(Vec<Vec<Strip>>, Vec<f64>), String> {
    let (traces, sections, wallsize) = (i32at(b, 12) as usize, i32at(b, 16) as usize, i32at(b, 20) as usize);
    let wb = 28 + 64 + sections * 4 + 32 * traces * sections; let sb = wb + wallsize; let nrec = wallsize / 32;
    let (mut secs, mut seclen) = (vec![], vec![]);
    for s in 0..sections {
        seclen.push(i32at(b, sb + s * 52 + 8) as f64 / TRK);
        let cnt = i32at(b, sb + s * 52 + 44); let first = i32at(b, sb + s * 52 + 48);
        if first < 0 || (first + cnt) as usize > nrec { return Err(format!("section {s} strip range {first}+{cnt} outside {nrec} records")); }
        let mut v = vec![];
        for k in first..first + cnt {
            let o = wb + 32 * k as usize; let t = i32at(b, o + 8) as i64;
            v.push(Strip { l0: i32at(b, o) as f64 / TRK, l1: i32at(b, o + 4) as f64 / TRK, typ: t, wall: (t & 0x800) != 0, height: i32at(b, o + 16) as f64 / TRK });
        }
        secs.push(v);
    }
    Ok((secs, seclen))
}

type Seg = (f64, f64, f64, f64);
fn vertical_grid(tris: &[MeshTri]) -> HashMap<(i64, i64), Vec<Seg>> {
    let c = 4.0f64; let mut grid: HashMap<(i64, i64), Vec<Seg>> = HashMap::new();
    let hyp32 = |a: f32, b: f32| (crate::hypot(a as f64, b as f64)) as f32;
    for t in tris {
        let (p1, p2, p3) = (t.p[0], t.p[1], t.p[2]);
        let (ux, uy, uz) = (p2[0] - p1[0], p2[1] - p1[1], p2[2] - p1[2]); let (vx, vy, vz) = (p3[0] - p1[0], p3[1] - p1[1], p3[2] - p1[2]);
        let (cx, cy, cz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
        let nl = ((cx * cx + cy * cy) + cz * cz).sqrt();
        if nl < 1e-9 || (cz.abs() / nl) as f64 > 0.3 { continue; }
        if ((p1[2].max(p2[2]).max(p3[2]) - p1[2].min(p2[2]).min(p3[2])) as f64) < HMIN { continue; }
        let pp = [(p1[0], p1[1]), (p2[0], p2[1]), (p3[0], p3[1])];
        let d = |a: (f32, f32), b: (f32, f32)| hyp32(a.0 - b.0, a.1 - b.1);
        let (a, b) = if d(pp[0], pp[1]) >= d(pp[0], pp[2]).max(d(pp[1], pp[2])) { (pp[0], pp[1]) } else if d(pp[0], pp[2]) >= d(pp[1], pp[2]) { (pp[0], pp[2]) } else { (pp[1], pp[2]) };
        let seg = (a.0 as f64, a.1 as f64, b.0 as f64, b.1 as f64);
        let (i0, i1) = (((a.0.min(b.0) as f64) / c).floor() as i64, ((a.0.max(b.0) as f64) / c).floor() as i64);
        let (j0, j1) = (((a.1.min(b.1) as f64) / c).floor() as i64, ((a.1.max(b.1) as f64) / c).floor() as i64);
        for i in i0..=i1 { for j in j0..=j1 { grid.entry((i, j)).or_default().push(seg); } }
    }
    grid
}

fn frame(reference: &[(f64, f64)], sub: usize, sec: usize, f: f64) -> (f64, f64, f64, f64) {
    let n = reference.len(); let t = (sec - 1) as f64 * sub as f64 + f * sub as f64;
    let k = ((t.floor() as i64 + 1).clamp(1, n as i64)) as usize; let u = t - (k - 1) as f64;
    let j = if k == n { 1 } else { k + 1 };
    let (a, b) = (reference[k - 1], reference[j - 1]);
    let (tx, tz) = (b.0 - a.0, b.1 - a.1); let tl = crate::hypot(tx, tz).max(1e-9);
    (a.0 + u * tx, a.1 + u * tz, -tz / tl, tx / tl)
}

fn hit(grid: &HashMap<(i64, i64), Vec<Seg>>, px: f64, pz: f64, nx: f64, nz: f64, e: f64, w: f64) -> f64 {
    let c = 4.0f64; let (mut best, mut bd) = (f64::NAN, f64::INFINITY); let mut seen: HashSet<[u64; 4]> = HashSet::new();
    let start = e - w; let stop = e + w + c; let n = ((stop - start) / c + 1e-9).floor() as i64 + 1;
    for q in 0..n.max(0) {
        let t = start + q as f64 * c; let tm = if t < e + w { t } else { e + w };
        let (x, z) = (px + nx * tm, pz + nz * tm);
        let (ci, cj) = ((x / c).floor() as i64, (z / c).floor() as i64);
        for i in ci - 1..=ci + 1 { for j in cj - 1..=cj + 1 {
            let Some(v) = grid.get(&(i, j)) else { continue };
            for sg in v {
                if !seen.insert([sg.0.to_bits(), sg.1.to_bits(), sg.2.to_bits(), sg.3.to_bits()]) { continue; }
                let (ax, az, bx, bz) = *sg; let (ex, ez) = (bx - ax, bz - az);
                let den = nx * ez - nz * ex; if den.abs() < 1e-9 { continue; }
                let tt = ((ax - px) * ez - (az - pz) * ex) / den; let ss = ((ax - px) * nz - (az - pz) * nx) / den;
                if !(0.0 <= ss && ss <= 1.0 && e - w <= tt && tt <= e + w) { continue; }
                if (tt - e).abs() < bd { bd = (tt - e).abs(); best = tt; }
            }
        } }
    }
    best
}

pub fn build_wall_table(trk: &[u8], classic: &ClassicWalls, curved: &[MeshTri], roadhat: Option<&TriangleHAT>) -> Result<WallTable, String> {
    let (strips, seclen) = read_walls(trk)?;
    let ns = strips.len(); let reference = &classic.reference; let sub = reference.len() / ns;
    if reference.len() != sub * ns { return Err("reference line is not a whole number of points per section".into()); }
    let nfp = NF + 1;
    let mut e: Vec<Vec<f64>> = strips.iter().map(|v| { let mut m = vec![0.0; v.len() * nfp]; for (k, st) in v.iter().enumerate() { for j in 0..nfp { m[k * nfp + j] = st.l0 + (st.l1 - st.l0) * j as f64 / NF as f64; } } m }).collect();
    let grid = vertical_grid(curved);
    if let Some(rh) = roadhat {
        let mut shift = vec![f64::NAN; ns * nfp];
        let onr = |x: f64, z: f64| rh.hat3d(x, z, f64::INFINITY).2;
        for si in 1..=ns { for j in 0..nfp {
            let f = j as f64 / NF as f64; let v = &strips[si - 1]; let m = &e[si - 1];
            let (mut a0, mut b0) = (f64::NAN, f64::NAN);
            for k in 0..v.len() - 1 {
                if (v[k].typ & 0x7ff) != 1 { continue; }
                let (ea, eb) = (m[k * nfp + j], m[(k + 1) * nfp + j]);
                if a0.is_nan() || eb - ea > b0 - a0 { a0 = ea; b0 = eb; }
            }
            if a0.is_nan() { continue; }
            let (c, w) = ((a0 + b0) / 2.0, b0 - a0);
            let (px, pz, nx, nz) = frame(reference, sub, si, f);
            let (mut best, mut bd, mut run0) = (f64::NAN, f64::INFINITY, f64::NAN);
            let start = c - 12.0; let cnt = ((c + 12.25 - start) / 0.25 + 1e-9).floor() as i64 + 1;
            for q in 0..cnt {
                let t = start + q as f64 * 0.25;
                let on = t <= c + 12.0 && onr(px + nx * t, pz + nz * t);
                if on && run0.is_nan() { run0 = t; }
                else if !on && !run0.is_nan() {
                    let rc = (run0 + t - 0.25) / 2.0; let rw = t - 0.25 - run0;
                    if rw >= 0.5 * w && rw <= w + ROADREG_WIDE && (rc - c).abs() < bd { bd = (rc - c).abs(); best = rc; }
                    run0 = f64::NAN;
                }
            }
            if !best.is_nan() && bd < 6.0 { shift[(si - 1) * nfp + j] = best - c; }
        } }
        let n = shift.len(); let mut sm = vec![0.0; n];
        for i in 0..n {
            let mut win: Vec<f64> = vec![];
            for d in -6i64..=6 { let x = shift[(((i as i64 + d) % n as i64 + n as i64) % n as i64) as usize]; if !x.is_nan() { win.push(x); } }
            if win.is_empty() { continue; }
            win.sort_by(|a, b| a.partial_cmp(b).unwrap()); sm[i] = win[(win.len() + 1) / 2 - 1];
        }
        for si in 1..=ns { for j in 0..nfp { let d = sm[(si - 1) * nfp + j]; let m = &mut e[si - 1]; for k in 0..strips[si - 1].len() { m[k * nfp + j] += d; } } }
    }
    for si in 1..=ns {
        let v = &strips[si - 1]; let e0 = e[si - 1].clone(); let n = v.len();
        for k in 0..n.saturating_sub(1) {
            if !(v[k].wall && v[k].height >= HMIN) { continue; }
            for kk in [k, k + 1] { for j in 0..nfp {
                let f = j as f64 / NF as f64; let (px, pz, nx, nz) = frame(reference, sub, si, f);
                let t = hit(&grid, px, pz, nx, nz, e0[kk * nfp + j], REG);
                if t.is_nan() { continue; }
                e[si - 1][kk * nfp + j] = t;
            } }
        }
        let m = &mut e[si - 1];
        let ok = (0..nfp).all(|j| (0..n.saturating_sub(1)).all(|k| m[k * nfp + j] <= m[(k + 1) * nfp + j] + 1e-6));
        for j in 0..nfp { let col_ok = (0..n.saturating_sub(1)).all(|k| m[k * nfp + j] <= m[(k + 1) * nfp + j] + 1e-6); if !col_ok { for k in 0..n { m[k * nfp + j] = e0[k * nfp + j]; } } }
        let _ = ok;
    }
    Ok(WallTable { strips, seclen, e, nf: NF, hmin: HMIN, pen: PEN, sgn: 1.0, ref_sub: sub })
}
