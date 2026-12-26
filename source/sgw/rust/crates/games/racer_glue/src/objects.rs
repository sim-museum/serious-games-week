// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ground::Ground;
use racer_data::jtrig32::{cos32, sin32};
use racer_data::meshbuild::{extract, Opts, Part};
use racer_data::parse3do::{parse_3do_bytes, ParseOpts};
use racer_data::trackobjs::{trackside_objects, ObjInst};
use racer_phys::jmath::trig::atan2;
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[derive(Clone, Copy, Debug, Default)]
pub struct Flags { pub monza: bool, pub watglen: bool, pub zandv: bool, pub spa: bool, pub nurb: bool }
impl Flags {
    pub fn for_dir(dir: &str) -> Flags {
        Flags { monza: dir == "monza", watglen: dir == "watglen", zandv: dir == "zandvort", spa: dir == "spa67", nurb: dir == "nurburg" }
    }
}

pub use racer_data::folder::Folder as Files;

pub struct ObjMesh { pub parts: Vec<Part>, pub ymn: f32, pub ymx: f32, pub lxmn: f32, pub lxmx: f32, pub lzmn: f32, pub lzmx: f32, pub lverts: Vec<(f32, f32)> }

pub const OBJ_ALIAS: [(&str, &str); 1] = [("house1a", "house1")];

#[derive(Clone, Debug)]
pub struct Stub { pub h: f32, pub wid: f32, pub pick: Option<(String, f32, f32)> }

pub struct Objects {
    pub flags: Flags,
    pub insts: Vec<ObjInst>,
    pub mesh: HashMap<String, ObjMesh>,
    pub stubs: HashMap<String, Stub>,
    pub lap: HashMap<String, (f64, f64)>,
    pub trkzlo: f32, pub trkzhi: f32,
}

fn fpground(t: &str) -> bool { let l = t.to_lowercase(); l.starts_with("grass") || l.starts_with("asph") || l.starts_with("terr") || l.starts_with("for_") || l.starts_with("tre") }

impl Objects {
    pub fn load(files: &Files, tdo: &[u8], flags: Flags, g: &Ground, aligned: &[(f64, f64)], trk_mesh_z: (f32, f32)) -> Objects {
        let mut objnames: HashSet<String> = HashSet::new();
        for n in files.names() { if let Some(s) = n.strip_suffix(".3do") { objnames.insert(s.to_string()); } }
        for (a, m) in OBJ_ALIAS { if objnames.contains(m) { objnames.insert(a.to_string()); } }
        let mut insts = trackside_objects(tdo, &objnames);
        let pitpush = if flags.watglen { 5.0 } else { 0.0 };
        if pitpush > 0.0 && !aligned.is_empty() {
            for i in insts.iter_mut() {
                if i.name != "pitbldg" { continue; }
                let (mut bd, mut bj) = (f64::INFINITY, 0usize);
                for (j, p) in aligned.iter().enumerate() { let d = (p.0 - i.x).powi(2) + (p.1 - i.y).powi(2); if d < bd { bd = d; bj = j; } }
                let (lx, ly) = aligned[bj]; let (dx, dy) = (i.x - lx, i.y - ly); let d = crate::hypot(dx, dy);
                if d < 1e-3 || d > 18.0 { continue; }
                i.x += dx / d * pitpush; i.y += dy / d * pitpush;
            }
        }
        let lapk = 500.0 / 0.0254;
        let mut lap: HashMap<String, (f64, f64)> = HashMap::new();
        let mut mesh: HashMap<String, ObjMesh> = HashMap::new(); let mut stubs: HashMap<String, Stub> = HashMap::new(); let mut seen: HashSet<String> = HashSet::new();
        let treeish = |nm: &str| nm.starts_with("tree") || nm.starts_with("newt");
        for inst in &insts {
            if !seen.insert(inst.name.clone()) { continue; }
            let bytes = files.file(&format!("{}.3do", inst.name)).or_else(|| OBJ_ALIAS.iter().find(|(a, _)| *a == inst.name).and_then(|(_, m)| files.file(&format!("{m}.3do"))));
            let Some(bytes) = bytes else { continue };
            let hr = g.trksurf.hat(inst.x, inst.y, g.cfg.polyline);
            let lp = if hr.found { hr.lapdist * lapk } else { f64::NAN };
            let po = ParseOpts { lappos: lp, laplen: g.trksurf.lap_length * lapk, ..Default::default() };
            lap.insert(inst.name.clone(), (lp, g.trksurf.lap_length * lapk));
            let Ok(parsed) = parse_3do_bytes(&bytes, Path::new(&inst.name), &po) else { continue };
            let full = extract(&parsed.mesh, &Opts { track: true, flatcol: true, livery: inst.name.clone(), ..Default::default() });
            let force_flat = treeish(&inst.name) && !(flags.monza || flags.watglen);
            if full.is_empty() || force_flat {
                let (h, wid, strs) = crate::placement::billboard_stub(&bytes);
                let pick = strs.iter().find_map(|s| files.texture(s).map(|t| (s.to_lowercase(), t.w as f32, t.h as f32)));
                stubs.insert(inst.name.clone(), Stub { h, wid, pick });
                continue;
            }
            let mut ex = vec!["ltraymap".to_string(), "lshad".to_string()];
            if inst.name == "startbox" { ex.extend(["sfbox01", "sfbox02", "sfbox03", "hay01", "hay02"].map(String::from)); }
            if flags.zandv { for k in 1..=9 { for c in [format!("people0{k}"), format!("People0{k}"), format!("PEOPLE0{k}")] { ex.push(c); } } }
            let parts = extract(&parsed.mesh, &Opts { track: true, flatcol: true, livery: inst.name.clone(), exclude: ex, ..Default::default() });
            if parts.is_empty() { continue; }
            let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
            let (mut xl, mut xh, mut zl, mut zh) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
            for p in &parts { for v in &p.pos { lo = lo.min(v[1]); hi = hi.max(v[1]); xl = xl.min(v[0]); xh = xh.max(v[0]); zl = zl.min(v[2]); zh = zh.max(v[2]); } }
            let mut vs: Vec<(f32, f32)> = vec![];
            for p in &parts { if fpground(&p.tex) { continue; } let mut k = 0; while k < p.pos.len() { vs.push((p.pos[k][0], p.pos[k][2])); k += 13; } }
            if vs.is_empty() { for p in &parts { let mut k = 0; while k < p.pos.len() { vs.push((p.pos[k][0], p.pos[k][2])); k += 13; } } }
            mesh.insert(inst.name.clone(), ObjMesh { parts, ymn: lo, ymx: hi, lxmn: xl, lxmx: xh, lzmn: zl, lzmx: zh, lverts: vs });
        }
        Objects { flags, insts, mesh, stubs, lap, trkzlo: trk_mesh_z.0, trkzhi: trk_mesh_z.1 }
    }
}

pub fn groundz(g: &Ground, x: f64, y: f64) -> f32 { let h = g.terrain.hat3d(x, y, f64::INFINITY); if h.2 { h.0 as f32 } else { -999.0 } }

pub fn edgez(g: &Ground, aligned: &[(f64, f64)], trkzlo: f32, x: f32, y: f32) -> f32 {
    let (mut tx, mut ty) = (0.0f64, 0.0f64); let mut bd = f64::INFINITY;
    for p in aligned { let dd = (p.0 - x as f64).powi(2) + (p.1 - y as f64).powi(2); if dd < bd { bd = dd; tx = p.0; ty = p.1; } }
    let (dx, dy) = (tx - x as f64, ty - y as f64); let d = crate::hypot(dx, dy);
    if d < 1e-3 { return trkzlo; }
    let lowest = |px: f64, py: f64| -> f32 {
        let gz = groundz(g, px, py); if gz <= -900.0 { return gz; }
        let mut r = gz as f64;
        for _ in 0..8 { let h = g.terrain.hat3d(px, py, r - 0.6); if !h.2 { break; } r = h.0; }
        r as f32
    };
    let lim = (d.min(400.0)) as f32;
    let nrad = ((lim as f64 - 8.0) / 8.0 + 1e-9).floor() as i64 + 1;
    for q in 0..nrad.max(0) {
        let rad = 8.0f32 * (q as f32 + 1.0); let mut best = f32::INFINITY;
        for k in 0..12 {
            let th = (2.0 * std::f64::consts::PI * k as f64 / 12.0) as f32;
            let gg = lowest((x + cos32(th) * rad) as f64, (y + sin32(th) * rad) as f64);
            if gg > -900.0 && gg < best { best = gg; }
        }
        if best < f32::INFINITY { return best; }
    }
    let (ux, uy) = (dx / d, dy / d); let mut s = 0.0f32;
    while (s as f64) < d {
        let gz = lowest(x as f64 + ux * s as f64, y as f64 + uy * s as f64);
        if gz > -900.0 { return gz; }
        s += 8.0;
    }
    trkzlo
}

impl Objects {
    pub fn onground(&self, g: &Ground, i: &ObjInst) -> bool {
        groundz(g, i.x, i.y) > -900.0 || (self.trkzlo - 150.0 < i.z as f32 && (i.z as f32) < self.trkzhi + 150.0)
    }
    pub fn ploz(&self, g: &Ground, aligned: &[(f64, f64)], i: &ObjInst) -> f32 {
        let gz = groundz(g, i.x, i.y);
        let gg = if gz > -900.0 { gz } else { edgez(g, aligned, self.trkzlo, i.x as f32, i.y as f32) };
        if i.z.is_finite() && (!(gz > -900.0) || (gg as f64 - i.z).abs() > 0.5) { i.z as f32 } else { gg }
    }
}

pub fn standcrowd(nm: &str) -> bool {
    ["grndpe", "pitpeo", "pitppl", "pplrow", "peprow", "plrow", "ppl", "people", "spect", "crowd", "grndp", "p_s"].iter().any(|p| nm.starts_with(p)) || (nm.starts_with("pelf") && nm != "pelfspa")
}
pub fn is_loose_person_pub(nm: &str) -> bool { is_loose_person(nm) }
fn is_loose_person(nm: &str) -> bool {
    nm != "pelfspa" && (["chrisa", "sergioa", "thomasa", "hatzia", "stefana", "starter"].contains(&nm)
        || ["ppl", "peop", "person", "pelf", "p_s", "grndp", "crowd", "spect", "flagger", "rescu", "photo", "fotograf"].iter().any(|p| nm.starts_with(p)))
}
pub fn bldgish(nm: &str) -> bool {
    let b = nm.as_bytes();
    let ho_bu = b.len() >= 3 && (nm.starts_with("ho") || nm.starts_with("bu")) && b[2].is_ascii_digit();
    ["lasad", "chut", "haus", "house", "ferme", "bldg", "hotel", "bld", "casa", "clhouse"].iter().any(|p| nm.starts_with(p)) || ho_bu || nm.contains("hotel")
}
fn spaflags_re(nm: &str) -> bool {
    let digit_after = |p: &str| nm.strip_prefix(p).map_or(false, |r| r.bytes().next().map_or(false, |c| c.is_ascii_digit()));
    digit_after("people") || nm.starts_with("peprow") || nm.starts_with("pelfspa") || digit_after("fla") || nm.starts_with("flagger") || nm.starts_with("spaflg") || nm.starts_with("speaker")
}

pub struct Rules<'a> { pub o: &'a Objects, pub g: &'a Ground, pub roadhat_is_terrain0: bool, pub roadhat: &'a racer_data::trihat::TriangleHAT }

impl<'a> Rules<'a> {
    const ROAD_HALFW: f64 = 9.0;
    pub fn spaflags_keep_pub(&self, i: &ObjInst) -> bool { self.spaflags_keep(i) }
    fn spaflags_keep(&self, i: &ObjInst) -> bool {
        if !self.o.flags.spa || !spaflags_re(&i.name) { return false; }
        let hr = self.g.trksurf.hat(i.x, i.y, self.g.cfg.polyline); hr.found && 8430.0 <= hr.lapdist && hr.lapdist <= 8660.0 && hr.lateral > 0.0
    }
    pub fn drop_name(&self, nm: &str) -> bool {
        let f = self.o.flags;
        if standcrowd(nm) { return true; }
        nm.starts_with("grass") || nm.starts_with("herbe") || nm == "infield" || nm.starts_with("single")
            || (nm.starts_with("intree") && !f.watglen) || ((nm.starts_with("treesrb") || nm.starts_with("treefill")) && !f.watglen)
            || is_loose_person(nm) || (f.nurb && nm.starts_with("trow"))
    }
    pub fn dropi(&self, i: &ObjInst) -> bool { self.drop_name(&i.name) && !self.spaflags_keep(i) }
    pub fn on_road(&self, x: f64, y: f64, halfw: f64) -> bool { let hr = self.g.trksurf.hat(x, y, self.g.cfg.polyline); hr.found && hr.lateral.abs() < halfw }
    pub fn onroad_crowd(&self, i: &ObjInst) -> bool { standcrowd(&i.name) && self.on_road(i.x, i.y, Self::ROAD_HALFW) }
    pub fn perp_crowd(&self, i: &ObjInst) -> bool {
        if !standcrowd(&i.name) { return false; }
        let hr = self.g.trksurf.hat(i.x, i.y, self.g.cfg.polyline);
        if hr.found && hr.lateral.abs() < Self::ROAD_HALFW + 12.0 {
            let ry = rem2pi_nearest(i.yaw - atan2(-hr.perp[1], hr.perp[0])).to_degrees().abs(); (60.0..=120.0).contains(&ry)
        } else { false }
    }
    fn keep_bldg(&self, nm: &str) -> bool { self.o.flags.spa && (nm == "house46" || nm == "lasad1") }
    pub fn onroad_bldg(&self, i: &ObjInst) -> bool {
        if !bldgish(&i.name) || self.keep_bldg(&i.name) { return false; }
        let hr = self.g.trksurf.hat(i.x, i.y, self.g.cfg.polyline); hr.found && hr.lateral.abs() < 4.0
    }
    pub fn onroad_fp(&self, i: &ObjInst) -> bool {
        let nm = i.name.as_str();
        let veg = ["bush", "shrub", "strauch", "hedge", "haie", "ppl", "people", "pplrow", "arm"].iter().any(|p| nm.starts_with(p)) || standcrowd(nm) || bldgish(nm) || self.o.flags.nurb;
        if !veg || self.keep_bldg(nm) { return false; }
        let spa_hid = self.o.flags.spa && (["house", "lasad"].iter().any(|p| nm.starts_with(p)) || (nm.starts_with("ho") && nm.as_bytes().get(2).map_or(false, |c| c.is_ascii_digit())));
        if spa_hid { return false; }
        let Some(m) = self.o.mesh.get(nm) else { return false };
        if m.lverts.is_empty() { return false; }
        let th = i.yaw; let (c, sn) = (crate::cos(th), crate::sin(th));
        let (mut near, mut ontar) = (f64::INFINITY, false);
        let tarmac_test = !self.roadhat_is_terrain0 && bldgish(nm);
        for &(lx, lz) in &m.lverts {
            let (lx, lz) = (lx as f64, lz as f64);
            let (rx, rz) = (lx * c + lz * sn, -lx * sn + lz * c);
            let (px, pz) = (i.x + rx, i.y - rz);
            let hr = self.g.trksurf.hat(px, pz, self.g.cfg.polyline);
            if hr.found { near = near.min(hr.lateral.abs()); }
            if tarmac_test && !ontar && hr.found && hr.on_track && self.roadhat.hat3d(px, pz, f64::INFINITY).2 { ontar = true; }
        }
        near < 4.1 || ontar
    }
    pub fn tallenough(&self, nm: &str) -> bool {
        let (lo, hi) = self.o.mesh.get(nm).map_or((0.0f32, 0.0f32), |m| (m.ymn, m.ymx));
        (hi - lo) > 0.25f32 || nm.starts_with("km_") || (self.o.flags.spa && nm.starts_with("armco")) || nm.starts_with("bushrow")
    }
    pub fn objkeep(&self, i: &ObjInst) -> bool {
        self.o.mesh.contains_key(&i.name) && !self.dropi(i) && !self.onroad_crowd(i) && !self.perp_crowd(i) && !self.onroad_bldg(i) && !self.onroad_fp(i)
            && self.tallenough(&i.name) && self.o.onground(self.g, i)
    }
}

fn rem2pi_nearest(x: f64) -> f64 { let t = std::f64::consts::TAU; let mut r = x - t * (x / t).round(); if r > std::f64::consts::PI { r -= t; } else if r < -std::f64::consts::PI { r += t; } r }

pub type M4 = [[f32; 4]; 4];
fn mul(a: &M4, b: &M4) -> M4 { let mut r = [[0.0f32; 4]; 4]; for i in 0..4 { for j in 0..4 { r[i][j] = ((a[i][0] * b[0][j] + a[i][1] * b[1][j]) + a[i][2] * b[2][j]) + a[i][3] * b[3][j]; } } r }
fn translate(t: [f32; 3]) -> M4 { [[1.0, 0.0, 0.0, t[0]], [0.0, 1.0, 0.0, t[1]], [0.0, 0.0, 1.0, t[2]], [0.0, 0.0, 0.0, 1.0]] }
fn roty(a: f32) -> M4 { let (c, s) = (cos32(a), sin32(a)); [[c, 0.0, s, 0.0], [0.0, 1.0, 0.0, 0.0], [-s, 0.0, c, 0.0], [0.0, 0.0, 0.0, 1.0]] }
fn rotz(a: f32) -> M4 { let (c, s) = (cos32(a), sin32(a)); [[c, -s, 0.0, 0.0], [s, c, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]] }
fn rotx(a: f32) -> M4 { let (c, s) = (cos32(a), sin32(a)); [[1.0, 0.0, 0.0, 0.0], [0.0, c, -s, 0.0], [0.0, s, c, 0.0], [0.0, 0.0, 0.0, 1.0]] }

impl Objects {
    pub fn matrix(&self, ploz: f32, i: &ObjInst) -> M4 {
        let yaw_sign = if self.flags.nurb && i.name.starts_with("gstand") { -1.0 } else { 1.0 };
        let th = -1.0 * yaw_sign * -i.yaw;
        let rollsign = if i.name.starts_with("armco") { 1.0 } else { 0.0 };
        let t = translate([i.x as f32, ploz, (-i.y) as f32]);
        mul(&mul(&mul(&t, &roty(th as f32)), &rotz((-1.0 * i.pitch) as f32)), &rotx((rollsign * i.roll) as f32))
    }
}

pub fn is_foliage_tex(files: &Files, tex: &str, cache: &mut HashMap<String, bool>) -> bool {
    let t = tex.to_lowercase();
    if let Some(&v) = cache.get(&t) { return v; }
    let v = (|| {
        let r = files.texture(&t)?; let n = (r.w as usize) * (r.h as usize);
        if !(n > 0 && r.px.len() >= 4 * n) { return Some(false); }
        let (mut sr, mut sg, mut sb, mut c) = (0.0f64, 0.0f64, 0.0f64, 0usize);
        let step = (n / 4096).max(1); let mut i = 0usize;
        while i < n { if r.px[4 * i + 3] >= 0x80 { sr += r.px[4 * i] as f64; sg += r.px[4 * i + 1] as f64; sb += r.px[4 * i + 2] as f64; c += 1; } i += step; }
        if c == 0 { return Some(false); }
        let (sr, sg, sb) = (sr / c as f64, sg / c as f64, sb / c as f64);
        Some(sg >= sr + 10.0 && sg >= sb)
    })().unwrap_or(false);
    cache.insert(t, v); v
}

pub struct Drawn { pub idx: usize, pub m: M4 }

impl Objects {
    pub fn drawn(&self, rules: &Rules, aligned: &[(f64, f64)], files: &Files) -> Vec<Drawn> {
        let mut cache = HashMap::new(); let mut out = vec![];
        for (idx, i) in self.insts.iter().enumerate() {
            if std::env::var_os("RV_LIST_INSTS").is_some() { eprintln!("inst {} at ({:.0}, {:.0}) mesh {} dropi {} crowd {} perp {} bldg {} fp {} tall {} onground {}", i.name, i.x, i.y, self.mesh.contains_key(&i.name), rules.dropi(i), rules.onroad_crowd(i), rules.perp_crowd(i), rules.onroad_bldg(i), rules.onroad_fp(i), rules.tallenough(&i.name), self.onground(rules.g, i)); }
            if !rules.objkeep(i) { continue; }
            let mut m = self.matrix(self.ploz(rules.g, aligned, i), i);
            let ps = &self.mesh[&i.name].parts;
            let (mut na, mut nf) = (0usize, 0usize);
            for p in ps { na += p.pos.len(); if is_foliage_tex(files, &p.tex, &mut cache) { nf += p.pos.len(); } }
            if nf as f64 > 0.5 * na as f64 {
                let mut lo = f64::INFINITY;
                for p in ps { for v in &p.pos {
                    let (vx, vy, vz) = (v[0] as f64, v[1] as f64, v[2] as f64);
                    let row = |r: usize| ((m[r][0] as f64 * vx + m[r][1] as f64 * vy) + m[r][2] as f64 * vz) + m[r][3] as f64;
                    let (wx, wy, wz) = (row(0), row(1), row(2));
                    let h = rules.g.terrain.hat3d(wx, -wz, f64::INFINITY);
                    if h.2 { lo = lo.min(wy - h.0); }
                } }
                if lo.is_finite() && 0.5 < lo && lo < 30.0 { m = mul(&translate([0.0, -(lo as f32), 0.0]), &m); }
            }
            out.push(Drawn { idx, m });
        }
        out
    }
    pub fn objground(&self, drawn: &[Drawn]) -> Option<racer_data::trihat::TriangleHAT> {
        use racer_data::trihat::{Tri, TriangleHAT};
        let gtex = |lt: &str| lt.contains("gras") || lt.contains("asph") || lt == "asfa" || lt.starts_with("aspgr");
        let mut tris: Vec<Tri> = vec![];
        for d in drawn {
            let m = &d.m;
            let tf = |v: [f32; 3]| -> [f64; 3] {
                let r = |q: usize| (((m[q][0] * v[0] + m[q][1] * v[1]) + m[q][2] * v[2]) + m[q][3]) as f64;
                [r(0), r(1), -r(2)]
            };
            for p in &self.mesh[&self.insts[d.idx].name].parts {
                if !gtex(&p.tex.to_lowercase()) { continue; }
                for t in p.pos.chunks_exact(3) {
                    let (a, b, c) = (tf(t[0]), tf(t[1]), tf(t[2]));
                    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                    let nl = ((n[0] * n[0] + n[1] * n[1]) + n[2] * n[2]).sqrt();
                    if nl > 1e-9 && n[1].abs() / nl > 0.7 { tris.push(Tri { a, b, c }); }
                }
            }
        }
        if tris.is_empty() { None } else { Some(TriangleHAT::new(tris, 20.0).unwrap()) }
    }
}
