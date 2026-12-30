// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::jtrig32::{cos32, sin32};
use racer_phys::jmath::trig::{cos, sin};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

static GEMM_FMA: AtomicBool = AtomicBool::new(true);
pub fn set_gemm_fma(on: bool) {
    GEMM_FMA.store(on, Ordering::Relaxed);
}

pub type Mat4 = [[f64; 4]; 4];
pub const I4: Mat4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

fn mul4(a: &Mat4, b: &Mat4) -> Mat4 {
    let fma = GEMM_FMA.load(Ordering::Relaxed);
    let mut c = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            let mut acc = 0.0f64;
            for k in 0..4 {
                acc = if fma { a[i][k].mul_add(b[k][j], acc) } else if k == 0 { a[i][0] * b[0][j] } else { acc + a[i][k] * b[k][j] };
            }
            c[i][j] = acc;
        }
    }
    c
}
fn mul3(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut c = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            c[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    c
}

enum Ang {
    F32([f32; 3]),
    Zero,
}
fn posmat(d: [f32; 3], m: Ang, s: f64) -> Mat4 {
    let ((cx, sx), (cy, sy), (cz, sz)) = match m {
        Ang::F32(m) => ((cos32(m[0]) as f64, sin32(m[0]) as f64), (cos32(m[1]) as f64, sin32(m[1]) as f64), (cos32(m[2]) as f64, sin32(m[2]) as f64)),
        Ang::Zero => ((cos(0.0), sin(0.0)), (cos(0.0), sin(0.0)), (cos(0.0), sin(0.0))),
    };
    let rx = [[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]];
    let ry = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
    let rz = [[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]];
    let r = mul3(&mul3(&rz, &ry), &rx);
    let cl = |x: f32| if (x as f64).abs() > 5.0 { 0.0 } else { x as f64 };
    let mut o = I4;
    for i in 0..3 {
        for j in 0..3 {
            o[i][j] = r[i][j] * s;
        }
        o[i][3] = cl(d[i]);
    }
    o
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tri {
    pub p: [[f32; 3]; 3],
    pub n: [[f32; 3]; 3],
    pub uv: [[f32; 2]; 3],
    pub tex: String,
    pub col: [f32; 3],
    pub flat: bool,
    pub ptype: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh3do {
    pub tris: Vec<Tri>,
    pub textures: Vec<String>,
    pub groups: Vec<i64>,
}

#[derive(Clone, Debug)]
pub struct EnvOpts {
    pub hide_groups: HashSet<i64>,
    pub hide_group_env: Vec<String>,
    pub hide_parked: bool,
    pub park_ident: bool,
    pub track_slots: HashSet<i64>,
    pub lod_all: bool,
    pub lod_pick_max: bool,
    pub lod_nulls: bool,
    pub lod_lappos: bool,
    pub switch_vars: HashSet<i64>,
    pub switch_force: HashMap<i64, i64>,
    pub skip_ext: Vec<String>,
    pub park_offset: [f64; 3],
}
impl Default for EnvOpts {
    fn default() -> Self {
        EnvOpts { hide_groups: HashSet::new(), hide_group_env: vec![], hide_parked: false, park_ident: false, track_slots: HashSet::new(), lod_all: false,
            lod_pick_max: false, lod_nulls: false, lod_lappos: true, switch_vars: HashSet::new(), switch_force: HashMap::new(), skip_ext: vec![], park_offset: [0.0; 3] }
    }
}
impl EnvOpts {
    pub fn with_switch_spec(mut self, spec: &str) -> Self {
        for e in spec.split(',').filter(|e| !e.is_empty()) {
            let parts: Vec<&str> = e.split('=').collect();
            let v: i64 = parts[0].parse().unwrap();
            self.switch_vars.insert(v);
            if parts.len() == 2 {
                self.switch_force.insert(v, parts[1].parse().unwrap());
            }
        }
        self
    }
}

#[derive(Clone, Debug)]
pub struct ParseOpts {
    pub env: EnvOpts,
    pub textable: Option<Vec<String>>,
    pub mroot: Option<Mat4>,
    pub extdepth: i64,
    pub lappos: f64,
    pub laplen: f64,
    pub eye: Option<[f64; 3]>,
}
impl Default for ParseOpts {
    fn default() -> Self {
        ParseOpts { env: EnvOpts::default(), textable: None, mroot: None, extdepth: 0, lappos: f64::NAN, laplen: f64::NAN, eye: None }
    }
}

#[derive(Debug, Default)]
pub struct Parsed {
    pub mesh: Mesh3do,
    pub planecull: i64,
    pub bandtag: Option<HashMap<[i32; 3], i32>>,
    pub bandstat: Option<[i64; 5]>,
    pub band_groups: Option<Vec<i64>>,
}

const BANDSHIFT: u32 = 40;

pub fn band_tags(tris: &[Tri], groups: &[i64]) -> HashMap<[i32; 3], i32> {
    let mut bt: HashMap<[i32; 3], i32> = HashMap::new();
    for (t, g) in tris.iter().zip(groups.iter()) {
        let k: [i32; 3] = std::array::from_fn(|j| (100.0 * (t.p[0][j] as f64 + t.p[1][j] as f64 + t.p[2][j] as f64)).round_ties_even() as i32);
        let g2 = g >> BANDSHIFT;
        let tg: i32 = if g2 == 0 { 0 } else { (((g2 >> 2) << 3) | (1 << ((g2 & 3) - 1))) as i32 };
        let nv = match bt.get(&k) {
            None => tg,
            Some(&old) => if old != 0 && tg != 0 && (old >> 3) == (tg >> 3) { old | tg } else { 0 },
        };
        bt.insert(k, nv);
    }
    bt
}

struct Ctx<'a> {
    b: &'a [u8],
    path: PathBuf,
    o: &'a ParseOpts,
    prim_off: usize,
    xyz_off: usize,
    norm_off: usize,
    plan_off: usize,
    nverts: i64,
    nplan: i64,
    stroff: HashMap<i64, String>,
    tris: Vec<Tri>,
    groups: Vec<i64>,
    curtag: i64,
    treeid: HashMap<i64, i64>,
    used_tex: HashSet<String>,
    visited: HashSet<i64>,
    parkdepth: i64,
    swv: HashMap<i64, i64>,
    curtable: Option<Vec<String>>,
    planecull: i64,
}

impl Ctx<'_> {
    fn u32(&self, o: i64) -> u32 {
        if o < 0 || o as usize + 4 > self.b.len() {
            return 0;
        }
        let o = o as usize;
        u32::from_le_bytes([self.b[o], self.b[o + 1], self.b[o + 2], self.b[o + 3]])
    }
    fn i32(&self, o: i64) -> i32 {
        self.u32(o) as i32
    }
    fn f32(&self, o: i64) -> f32 {
        f32::from_bits(self.u32(o))
    }
    fn vert(&self, n: i64) -> [f32; 3] {
        let o = self.xyz_off as i64 + n * 16;
        [self.f32(o + 4), self.f32(o + 8), self.f32(o + 12)]
    }
    fn nrm(&self, n: i64) -> [f32; 3] {
        if self.norm_off == 0 {
            return [0.0, 1.0, 0.0];
        }
        let o = self.norm_off as i64 + n * 16;
        [self.f32(o + 4), self.f32(o + 8), self.f32(o + 12)]
    }
    fn rv(&self, base: i64, cnt: usize) -> Vec<i64> {
        (0..cnt).map(|k| self.u32(base + k as i64 * 4) as i64).collect()
    }
    fn ru(&self, base: i64, cnt: usize) -> Vec<[f32; 2]> {
        (0..cnt).map(|k| [self.f32(base + k as i64 * 8), self.f32(base + k as i64 * 8 + 4)]).collect()
    }
    fn ok(c: u32) -> usize {
        if 0 < c && c <= 64 { c as usize } else { 0 }
    }
}

fn rgb(c: u32) -> [f32; 3] {
    [(((c >> 16) & 0xff) as f64 / 255.0) as f32, (((c >> 8) & 0xff) as f64 / 255.0) as f32, ((c & 0xff) as f64 / 255.0) as f32]
}

impl Ctx<'_> {
    #[allow(clippy::too_many_arguments)]
    fn emit(&mut self, verts: Vec<i64>, uvs: Vec<[f32; 2]>, norms: Vec<i64>, tex: &str, m: &Mat4, grp: i64, col: [f32; 3], ptype: u32) {
        if verts.len() < 3 || verts.len() > 64 {
            return;
        }
        if verts.iter().any(|&v| v < 0 || v >= self.nverts) {
            return;
        }
        self.used_tex.insert(tex.to_string());
        let txp = |p: [f32; 3]| -> [f32; 3] {
            let (x, y, z) = (p[0] as f64, p[1] as f64, p[2] as f64);
            [(m[0][0] * x + m[0][1] * y + m[0][2] * z + m[0][3]) as f32, (m[1][0] * x + m[1][1] * y + m[1][2] * z + m[1][3]) as f32, (m[2][0] * x + m[2][1] * y + m[2][2] * z + m[2][3]) as f32]
        };
        let txn = |n: [f32; 3]| -> [f32; 3] {
            let (a, b, c) = (n[0] as f64, n[1] as f64, n[2] as f64);
            let x = m[0][0] * a + m[0][1] * b + m[0][2] * c;
            let y = m[1][0] * a + m[1][1] * b + m[1][2] * c;
            let z = m[2][0] * a + m[2][1] * b + m[2][2] * c;
            let mut l = (x * x + y * y + z * z).sqrt();
            if l < 1e-9 {
                l = 1.0;
            }
            [(x / l) as f32, (y / l) as f32, (z / l) as f32]
        };
        let p: Vec<[f32; 3]> = verts.iter().map(|&v| txp(self.vert(v))).collect();
        let (mut nx, mut ny, mut nz) = (0f32, 0f32, 0f32);
        for k in 0..p.len() {
            let a = p[k];
            let c = p[(k + 1) % p.len()];
            nx += (a[1] - c[1]) * (a[2] + c[2]);
            ny += (a[2] - c[2]) * (a[0] + c[0]);
            nz += (a[0] - c[0]) * (a[1] + c[1]);
        }
        let mut l = (nx * nx + ny * ny + nz * nz).sqrt();
        if l < 1e-9f32 {
            l = 1.0;
        }
        let fnrm = [nx / l, ny / l, nz / l];
        let nn: Vec<[f32; 3]> = if norms.is_empty() { vec![fnrm; p.len()] } else { norms.iter().map(|&n| txn(self.nrm(n))).collect() };
        let isflat = uvs.is_empty();
        let uv: Vec<[f32; 2]> = if isflat { vec![[0.0, 0.0]; p.len()] } else { uvs };
        let o = &self.o.env;
        let hidden = (o.hide_parked && self.parkdepth > 0) || o.hide_group_env.iter().any(|g| *g == grp.to_string()) || o.hide_groups.contains(&grp);
        if !hidden {
            for k in 1..p.len() - 1 {
                self.tris.push(Tri { p: [p[0], p[k], p[k + 1]], n: [nn[0], nn[k], nn[k + 1]], uv: [uv[0], uv[k], uv[k + 1]], tex: tex.to_string(), col, flat: isflat, ptype });
                self.groups.push(grp + (self.curtag << BANDSHIFT));
            }
        }
    }

    fn walk(&mut self, off: i64, curtex: &str, depth: i64, m: &Mat4, grp: i64) {
        if off < 0 || self.visited.contains(&off) || depth > 220 {
            return;
        }
        self.visited.insert(off);
        let p = self.prim_off as i64 + off;
        if p + 4 > self.b.len() as i64 {
            return;
        }
        let typ = self.u32(p);
        match typ {
            0x04 => {
                let cnt = self.u32(p + 4) as i64;
                let segtree = cnt == 8 && {
                    let c8 = self.i32(p + 36) as i64;
                    c8 >= 0 && self.u32(self.prim_off as i64 + c8) == 0x10
                };
                let tid = if segtree && self.curtag == 0 {
                    let n = self.treeid.len() as i64 + 1;
                    *self.treeid.entry(off).or_insert(n)
                } else {
                    0
                };
                for k in 1..=cnt {
                    if segtree && !self.o.env.track_slots.is_empty() && k <= 7 && !self.o.env.track_slots.contains(&k) {
                        continue;
                    }
                    let t0 = self.curtag;
                    if tid > 0 {
                        self.curtag = if k <= 4 { 4 * tid + 1 } else if k <= 6 { 4 * tid + 2 } else if k == 7 { 4 * tid + 3 } else { 0 };
                    }
                    let c = self.i32(p + 4 + k * 4) as i64;
                    self.walk(c, curtex, depth + 1, m, grp);
                    self.curtag = t0;
                }
            }
            0x05 => {
                let child = self.i32(p + 4) as i64;
                let sub = self.u32(p + 8);
                let mut tex = curtex.to_string();
                if matches!(sub, 0x1 | 0x5 | 0xD) {
                    if let Some(s) = self.stroff.get(&(self.u32(p + 12) as i64)) {
                        tex = s.clone();
                    }
                }
                if sub == 0x11 {
                    let cnt = self.u32(p + 12) as i64;
                    if 0 < cnt && cnt <= 64 {
                        let tbl: Vec<String> = (0..cnt).map(|k| self.stroff.get(&(self.u32(p + 16 + k * 4) as i64)).cloned().unwrap_or_default()).collect();
                        self.curtable = Some(tbl);
                    }
                } else if matches!(sub, 0x20 | 0x24 | 0x2C) {
                    let slot = self.u32(p + 12) as i64;
                    if let Some(tt) = &self.curtable {
                        if 0 <= slot && slot < tt.len() as i64 && !tt[slot as usize].is_empty() {
                            tex = tt[slot as usize].clone();
                        }
                    }
                }
                self.walk(child, &tex, depth + 1, m, grp);
            }
            0x14 => {
                let idx = (self.u32(p + 4) & 0x3ff) as i64;
                if self.o.env.switch_vars.contains(&idx) && !self.o.env.switch_force.contains_key(&idx) {
                    let v = self.i32(p + 8) as i64;
                    self.swv.insert(idx, v);
                }
            }
            0x0E => {
                if self.o.extdepth < 2 {
                    let nm = self.stroff.get(&(self.u32(p + 4) as i64)).cloned().unwrap_or_default();
                    if !nm.is_empty() && !self.o.env.skip_ext.iter().any(|x| x.eq_ignore_ascii_case(&nm)) {
                        let dir = self.path.parent().map(|d| d.to_path_buf()).unwrap_or_default();
                        let want = format!("{nm}.3do").to_lowercase();
                        let mut hit: Option<PathBuf> = None;
                        let mut names: Vec<String> = std::fs::read_dir(if dir.as_os_str().is_empty() { Path::new(".") } else { &dir }).map(|r| r.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
                        names.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
                        for f in names {
                            if f.to_lowercase() == want {
                                hit = Some(dir.join(f));
                                break;
                            }
                        }
                        if let Some(hit) = hit {
                            let mut so = self.o.clone();
                            so.textable = self.curtable.clone();
                            so.mroot = Some(*m);
                            so.extdepth = self.o.extdepth + 1;
                            so.lappos = f64::NAN;
                            so.laplen = f64::NAN;
                            if let Ok(sub) = parse_3do(&hit, &so) {
                                self.tris.extend(sub.mesh.tris);
                                self.groups.extend(sub.mesh.groups);
                                for t in sub.mesh.textures {
                                    self.used_tex.insert(t);
                                }
                                self.planecull += sub.planecull;
                            }
                        }
                    }
                }
            }
            0x06..=0x0B => {
                let nchild: usize = match typ { 0x06 => 1, 0x07 | 0x0B => 2, 0x08 => 4, _ => 3 };
                let pl = self.u32(p + 4) as i64;
                let mut ks: Vec<usize> = (1..=nchild).collect();
                if let Some(eye) = self.o.eye {
                    if self.plan_off != 0 && 0 <= pl && pl < self.nplan && matches!(typ, 0x06..=0x09) {
                        let r3 = [[m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]], [m[2][0], m[2][1], m[2][2]]];
                        let v = [eye[0] - m[0][3], eye[1] - m[1][3], eye[2] - m[2][3]];
                        if det3(&r3).abs() > 1e-12 {
                            if let Some(le) = solve3(r3, v) {
                                let q = self.plan_off as i64 + pl * 16;
                                let pos = self.f32(q) as f64 * le[0] + self.f32(q + 4) as f64 * le[1] + self.f32(q + 8) as f64 * le[2] + self.f32(q + 12) as f64 >= 0.0;
                                ks = match typ {
                                    0x06 => if pos { vec![1] } else { vec![] },
                                    0x07 => if pos { vec![1] } else { vec![2] },
                                    0x08 => if pos { vec![4, 2, 1] } else { vec![1, 3, 4] },
                                    _ => if pos { vec![3, 2, 1] } else { vec![1, 3] },
                                };
                                self.planecull += (nchild - ks.len()) as i64;
                            }
                        }
                    }
                }
                for k in ks {
                    let c = self.i32(p + 8 + (k as i64 - 1) * 4) as i64;
                    self.walk(c, curtex, depth + 1, m, grp);
                }
            }
            0x0D | 0x13 | 0x16 => {
                let d = [self.f32(p + 4), self.f32(p + 8), self.f32(p + 12)];
                let mm = [self.f32(p + 16), self.f32(p + 20), self.f32(p + 24)];
                let s32 = self.f32(p + 28);
                let s = if s32 <= 0.0 { 1.0 } else { s32 as f64 };
                let parked = d.iter().any(|x| (*x as f64).abs() > 5.0);
                if parked {
                    self.parkdepth += 1;
                }
                let mut pm = if parked && self.o.env.park_ident { posmat(d, Ang::Zero, 1.0) } else { posmat(d, Ang::F32(mm), s) };
                if parked && self.o.env.park_offset != [0.0; 3] {
                    for i in 0..3 {
                        pm[i][3] += self.o.env.park_offset[i];
                    }
                }
                let nm = mul4(m, &pm);
                let c = self.i32(p + 8 * 4) as i64;
                self.walk(c, curtex, depth + 1, &nm, off);
                if parked {
                    self.parkdepth -= 1;
                }
            }
            0x19 => {
                let c = self.i32(p + 9 * 4) as i64;
                self.walk(c, curtex, depth + 1, m, grp);
            }
            0x11 => self.lod(p, curtex, depth, m, grp),
            0x81B => {
                let cnt = Self::ok(self.u32(p + 8));
                let vs = self.rv(p + 12, cnt);
                self.emit(vs, vec![], vec![], curtex, m, grp, rgb(self.u32(p + 4)), 0x81B);
            }
            0x81C => {
                let cnt = Self::ok(self.u32(p + 8));
                let vs = self.rv(p + 12, cnt);
                self.emit(vs, vec![], vec![], curtex, m, grp, rgb(self.u32(p + 4)), 0x81C);
            }
            0x81D => {
                let cnt = Self::ok(self.u32(p + 8));
                let (vs, ns) = (self.rv(p + 12, cnt), self.rv(p + 12 + cnt as i64 * 4, cnt));
                self.emit(vs, vec![], ns, curtex, m, grp, rgb(self.u32(p + 4)), 0x81D);
            }
            0x81E => {
                let cnt = Self::ok(self.u32(p + 8));
                let (vs, ns) = (self.rv(p + 12, cnt), self.rv(p + 12 + 2 * cnt as i64 * 4, cnt));
                self.emit(vs, vec![], ns, curtex, m, grp, rgb(self.u32(p + 4)), 0x81E);
            }
            0x81F | 0x820 => {
                let cnt = Self::ok(self.u32(p + 12));
                let (vs, uv) = (self.rv(p + 16 + cnt as i64 * 8, cnt), self.ru(p + 16, cnt));
                self.emit(vs, uv, vec![], curtex, m, grp, rgb(self.u32(p + 8)), typ);
            }
            0x821 => {
                let cnt = Self::ok(self.u32(p + 12));
                let (vs, uv, ns) = (self.rv(p + 16 + cnt as i64 * 8, cnt), self.ru(p + 16, cnt), self.rv(p + 16 + cnt as i64 * 12, cnt));
                self.emit(vs, uv, ns, curtex, m, grp, rgb(self.u32(p + 8)), 0x821);
            }
            0x1F => {
                let cnt = Self::ok(self.u32(p + 12));
                let (vs, uv) = (self.rv(p + 16 + cnt as i64 * 8, cnt), self.ru(p + 16, cnt));
                self.emit(vs, uv, vec![], curtex, m, grp, rgb(self.u32(p + 8)), 0x1F);
            }
            0x20 => {
                let cnt = Self::ok(self.u32(p + 16));
                let (vs, uv) = (self.rv(p + 20 + cnt as i64 * 8, cnt), self.ru(p + 20, cnt));
                self.emit(vs, uv, vec![], curtex, m, grp, [1.0, 1.0, 1.0], 0x20);
            }
            0x21 => {
                let cnt = Self::ok(self.u32(p + 12));
                let (vs, uv, ns) = (self.rv(p + 16 + cnt as i64 * 8, cnt), self.ru(p + 16, cnt), self.rv(p + 16 + cnt as i64 * 12, cnt));
                self.emit(vs, uv, ns, curtex, m, grp, [1.0, 1.0, 1.0], 0x21);
            }
            _ => {}
        }
    }

    fn lod(&mut self, p: i64, curtex: &str, depth: i64, m: &Mat4, grp: i64) {
        let cnt = self.u32(p + 16) as i64;
        if !(0 < cnt && cnt <= 4096) {
            return;
        }
        let ds: Vec<f32> = (0..cnt).map(|k| self.f32(p + 20 + k * 8)).collect();
        let offs: Vec<i64> = (0..cnt).map(|k| self.i32(p + 20 + k * 8 + 4) as i64).collect();
        let live: Vec<usize> = (0..cnt as usize).filter(|&k| self.o.env.lod_nulls || offs[k] >= 0).collect();
        let (src, op) = (self.u32(p + 4), self.u32(p + 12));
        let var = (self.u32(p + 8) & 0x3ff) as i64;
        let lod_all = self.o.env.lod_all;
        let (lappos, laplen) = (self.o.lappos, self.o.laplen);
        if !lod_all && src == 4 && op == 5 && self.swv.contains_key(&var) {
            let k = self.swv[&var] + 1;
            if 1 <= k && k <= cnt && offs[(k - 1) as usize] >= 0 {
                self.walk(offs[(k - 1) as usize], curtex, depth + 1, m, grp);
            }
        } else if !lod_all && src == 1 && (1..=3).contains(&op) && lappos.is_finite() && self.o.env.lod_lappos {
            let mut cands: Vec<usize> = vec![];
            for i in 0..=72 {
                let dv = -18.0e6 + i as f64 * 0.5e6;
                let mut v = lappos + dv;
                if laplen.is_finite() && laplen > 0.0 {
                    v = crate::trk::jmod(v, laplen);
                }
                if v < 0.0 {
                    continue;
                }
                for k in 0..cnt as usize {
                    let d = ds[k] as f64;
                    let hit = if op == 1 { v <= d } else if op == 2 { v >= d } else { v == d };
                    if !hit {
                        continue;
                    }
                    if offs[k] >= 0 && !cands.contains(&k) {
                        cands.push(k);
                    }
                    break;
                }
            }
            let mut best: Option<usize> = None;
            let mut bestn: i64 = -1;
            if cands.len() == 1 {
                best = Some(cands[0]);
            } else {
                for &k in &cands {
                    let (nt, ng) = (self.tris.len(), self.groups.len());
                    let vis = self.visited.clone();
                    self.walk(offs[k], curtex, depth + 1, m, grp);
                    let n = (self.tris.len() - nt) as i64;
                    self.tris.truncate(nt);
                    self.groups.truncate(ng);
                    self.visited = vis;
                    if n > bestn {
                        bestn = n;
                        best = Some(k);
                    }
                }
            }
            if let Some(b) = best {
                self.walk(offs[b], curtex, depth + 1, m, grp);
            }
        } else if !lod_all && distinct(&ds) > 1 && !live.is_empty() {
            let mut k = live[0];
            for &j in &live[1..] {
                if (self.o.env.lod_pick_max && ds[j] > ds[k]) || (!self.o.env.lod_pick_max && ds[j] < ds[k]) {
                    k = j;
                }
            }
            self.walk(offs[k], curtex, depth + 1, m, grp);
        } else {
            for k in 0..cnt as usize {
                self.walk(offs[k], curtex, depth + 1, m, grp);
            }
        }
    }
}

fn distinct(ds: &[f32]) -> usize {
    let mut u: Vec<u32> = ds.iter().map(|x| x.to_bits()).collect();
    u.sort_unstable();
    u.dedup();
    u.len()
}

fn det3(a: &[[f64; 3]; 3]) -> f64 {
    let mut m = *a;
    let mut det = 1.0;
    for k in 0..3 {
        let mut p = k;
        for i in k + 1..3 {
            if m[i][k].abs() > m[p][k].abs() {
                p = i;
            }
        }
        if m[p][k] == 0.0 {
            return 0.0;
        }
        if p != k {
            m.swap(k, p);
            det = -det;
        }
        det *= m[k][k];
        for i in k + 1..3 {
            let f = m[i][k] / m[k][k];
            for j in k + 1..3 {
                m[i][j] -= f * m[k][j];
            }
        }
    }
    det
}
fn solve3(a: [[f64; 3]; 3], b: [f64; 3]) -> Option<[f64; 3]> {
    let mut m = a;
    let mut x = b;
    for k in 0..3 {
        let mut p = k;
        for i in k + 1..3 {
            if m[i][k].abs() > m[p][k].abs() {
                p = i;
            }
        }
        if m[p][k] == 0.0 {
            return None;
        }
        m.swap(k, p);
        x.swap(k, p);
        let r = 1.0 / m[k][k];
        for i in k + 1..3 {
            m[i][k] *= r;
        }
        for j in k + 1..3 {
            for i in k + 1..3 {
                m[i][j] -= m[i][k] * m[k][j];
            }
        }
        for i in k + 1..3 {
            x[i] -= m[i][k] * x[k];
        }
    }
    for k in (0..3).rev() {
        x[k] /= m[k][k];
        for i in 0..k {
            x[i] -= m[i][k] * x[k];
        }
    }
    Some(x)
}

pub fn parse_3do(path: &Path, o: &ParseOpts) -> Result<Parsed, String> {
    let b = std::fs::read(path).map_err(|e| e.to_string())?;
    parse_3do_bytes(&b, path, o)
}

pub fn parse_3do_bytes(b: &[u8], path: &Path, o: &ParseOpts) -> Result<Parsed, String> {
    if b.len() < 4 || &b[0..4] != b"4OD3" {
        return Err(format!("not a 3DO4 file: {}", path.display()));
    }
    let rd = |o: usize| -> u32 { if o + 4 > b.len() { 0 } else { u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) } };
    let (mut xyz_off, mut norm_off, mut strn_off, mut prim_off, mut strn_size, mut nverts, mut plan_off, mut nplan) = (0usize, 0usize, 0usize, 0usize, 0usize, 0i64, 0usize, 0i64);
    let mut off = 12usize;
    while off + 12 <= b.len() {
        let t = &b[off..off + 4];
        let sz = rd(off + 8) as usize;
        let data = off + 12;
        match t {
            b"SZYX" => { xyz_off = data; nverts = (sz / 16) as i64; }
            b"MRON" => norm_off = data,
            b"NRTS" => { strn_off = data; strn_size = sz; }
            b"MIRP" => prim_off = data,
            b"NALP" => { plan_off = data; nplan = (sz / 16) as i64; }
            _ => {}
        }
        off = data + sz;
        off += (4 - off % 4) % 4;
    }
    if prim_off == 0 {
        return Err(format!("no PRIM section in {}", path.display()));
    }
    let mut strings: Vec<String> = vec![];
    if strn_off != 0 {
        let mut cur: Vec<u8> = vec![];
        for i in strn_off..strn_off + strn_size {
            let c = b[i];
            if c == 0xFF {
                break;
            } else if c == 0 {
                strings.push(String::from_utf8_lossy(&cur).into_owned());
                cur.clear();
            } else {
                cur.push(c);
            }
        }
        if !cur.is_empty() {
            strings.push(String::from_utf8_lossy(&cur).into_owned());
        }
    }
    let mut stroff = HashMap::new();
    let mut pp = 0i64;
    for s in &strings {
        stroff.insert(pp, s.clone());
        pp += s.len() as i64 + 1;
    }
    let mut c = Ctx {
        b, path: path.to_path_buf(), o, prim_off, xyz_off, norm_off, plan_off, nverts, nplan, stroff, tris: vec![], groups: vec![], curtag: 0,
        treeid: HashMap::new(), used_tex: HashSet::new(), visited: HashSet::new(), parkdepth: 0, swv: o.env.switch_force.clone(), curtable: o.textable.clone(), planecull: 0,
    };
    let root = c.u32(prim_off as i64) as i64;
    let m0 = o.mroot.unwrap_or(I4);
    c.walk(root, "", 0, &m0, 0);
    let mut textures: Vec<String> = c.used_tex.iter().cloned().collect();
    textures.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    let mut out = Parsed { mesh: Mesh3do { tris: c.tris, textures, groups: c.groups }, planecull: c.planecull, bandtag: None, bandstat: None, band_groups: None };
    if !c.treeid.is_empty() {
        if o.extdepth == 0 {
            let bt = band_tags(&out.mesh.tris, &out.mesh.groups);
            let tagged = out.mesh.groups.iter().filter(|&&g| (g >> BANDSHIFT) > 0).count() as i64;
            let shared = bt.values().filter(|&&x| (x & 7).count_ones() > 1).count() as i64;
            let untagged = bt.values().filter(|&&x| x == 0).count() as i64;
            out.bandstat = Some([c.treeid.len() as i64, tagged, bt.len() as i64, shared, untagged]);
            out.bandtag = Some(bt);
            out.band_groups = Some(out.mesh.groups.clone());
        }
        let mask = (1i64 << BANDSHIFT) - 1;
        out.mesh.groups = out.mesh.groups.iter().map(|g| g & mask).collect();
    }
    Ok(out)
}
