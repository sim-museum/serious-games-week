// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ground::Ground;
use racer_data::trihat::TriangleHAT;

pub const CARW: f64 = 0.95;

fn corridor_tarmac(g: &Ground, roadhat: &TriangleHAT, x: f64, z: f64) -> bool {
    roadhat.hat3d(x, z, f64::INFINITY).2 && { let h = g.trksurf.hat(x, z, g.cfg.polyline); h.found && h.on_track }
}

pub fn box_covers_tarmac(g: &Ground, roadhat: &TriangleHAT, roadhat_is_terrain0: bool, cx: f64, cz: f64, hx: f64, hz: f64, psi: f64) -> bool {
    if roadhat_is_terrain0 { return false; }
    if hx.min(hz) < 0.5 { return corridor_tarmac(g, roadhat, cx, cz); }
    let (c, sn) = (crate::cos(psi), crate::sin(psi));
    let nx = 3.max((5.0 * hx).ceil() as i64); let nz = 3.max((5.0 * hz).ceil() as i64);
    for ix in 0..=nx { for iz in 0..=nz {
        let lx = -hx + 2.0 * hx * ix as f64 / nx as f64; let lz = -hz + 2.0 * hz * iz as f64 / nz as f64;
        let (px, pz) = (cx + c * lx + sn * lz, cz + sn * lx - c * lz);
        if corridor_tarmac(g, roadhat, px, pz) { return true; }
    } }
    false
}

pub fn disc_clear_radius(g: &Ground, roadhat: &TriangleHAT, roadhat_is_terrain0: bool, ox: f64, oz: f64, r: f64) -> f64 {
    if roadhat_is_terrain0 { return r; }
    let mut best = r;
    let n = 3.max((5.0 * r).ceil() as i64);
    for ix in -n..=n { for iz in -n..=n {
        let (px, pz) = (ox + r * ix as f64 / n as f64, oz + r * iz as f64 / n as f64);
        let d = crate::hypot(px - ox, pz - oz) - CARW - 0.1;
        if d >= best { continue; }
        if corridor_tarmac(g, roadhat, px, pz) { best = crate::max(d, 0.0); }
    } }
    best
}

use crate::objects::Rules;
use crate::walls::Solid;
use racer_data::trackobjs::ObjInst;

pub fn solid_r(nm: &str) -> f64 {
    let sw = |ps: &[&str]| ps.iter().any(|p| nm.starts_with(p));
    if sw(&["hut", "pitbldg", "hotel", "bigbosch", "longtent", "chut", "lasad", "haus", "house", "ferme"]) || nm == "mega2" { 5.0 }
    else if sw(&["gstand", "grand", "tribun", "camstnd", "mgrand"]) { 6.0 }
    else if sw(&["tower", "megafon"]) { 2.0 }
    else if sw(&["haie", "bush", "shrub", "hedge", "haystk"]) { 1.5 }
    else if sw(&["armco", "barrier", "fence", "wall"]) { 1.2 }
    else if sw(&["caravn", "vwvan", "ftruck", "ambul", "rescu"]) || nm == "car2" { 2.4 }
    else { 0.0 }
}
pub fn solid_soft(nm: &str) -> bool { ["haie", "bush", "shrub", "hedge", "hay", "straw"].iter().any(|p| nm.starts_with(p)) }

pub fn geom_r(o: &crate::objects::Objects, nm: &str) -> f64 {
    let person = ["flagger", "peo", "ppl", "crowd", "grndpe", "spect", "marshal", "pitppl", "pitpeo"].iter().any(|p| nm.starts_with(p));
    if person { return 0.0; }
    let b = nm.as_bytes();
    let ground_like = ["fill", "pitgrnd", "pitfill", "grnd", "ground", "terr"].iter().any(|p| nm.starts_with(p)) || nm.contains("fillgrnd") || (nm.starts_with("ter") && b.get(3).map_or(false, |c| c.is_ascii_digit()));
    if ground_like { return 0.0; }
    let t = nm.trim_end_matches(|c: char| c.is_ascii_digit());
    if t.ends_with("bk") { return 0.0; }
    let Some(m) = o.mesh.get(nm) else { return 0.0 };
    let w = m.lxmx - m.lxmn; let d = m.lzmx - m.lzmn; let h = m.ymx - m.ymn;
    if !(h > 1.0f32) { return 0.0; }
    if (w.max(d) as f64) > 40.0 { return 0.0; }
    let r = (w.min(d) as f64) / 2.0;
    if r < 0.5 || r > 8.0 { return 0.0; }
    r
}

pub struct BuiltSolids { pub solids: Vec<Solid>, pub boxes: Vec<Option<(f64, f64, f64)>>, pub names: Vec<String> }

pub fn build_solids(rules: &Rules) -> BuiltSolids {
    let g = rules.g; let o = rules.o;
    let mut solids: Vec<Solid> = vec![]; let mut boxes: Vec<Option<(f64, f64, f64)>> = vec![]; let mut names: Vec<String> = vec![];
    let mut seen: std::collections::HashSet<(u64, u64, u64, bool)> = std::collections::HashSet::new();
    let covers = |cx: f64, cz: f64, hx: f64, hz: f64, psi: f64| box_covers_tarmac(g, rules.roadhat, rules.roadhat_is_terrain0, cx, cz, hx, hz, psi);
    let exempt = |n: &str| ["armco", "fence", "rail", "barrier", "wall", "bushrow", "haie"].iter().any(|p| n.starts_with(p));
    let ins: &Vec<ObjInst> = &o.insts;
    for i in ins {
        let nml = i.name.as_str();
        let mut r = solid_r(nml);
        if r <= 0.0 { r = geom_r(o, nml); }
        if r <= 0.0 || !o.onground(g, i) { continue; }
        if rules.on_road(i.x, i.y, 4.0) { continue; }
        let drawn_mesh = o.mesh.contains_key(nml);
        if drawn_mesh && (rules.dropi(i) || rules.onroad_crowd(i) || rules.perp_crowd(i) || rules.onroad_bldg(i) || rules.onroad_fp(i)) { continue; }
        if rules.onroad_fp(i) || rules.onroad_bldg(i) || rules.onroad_crowd(i) || rules.perp_crowd(i) { continue; }
        if !exempt(nml) && drawn_mesh {
            if rules.drop_name(nml) { continue; }
            let m = &o.mesh[nml]; if !((m.ymx - m.ymn) > 1.0f32) { continue; }
        }
        let tilted = i.pitch.abs() > 0.35 || i.roll.abs() > 0.35;
        let soft = solid_soft(nml);
        let key = (i.x.to_bits(), i.y.to_bits(), r.to_bits(), soft);
        if !seen.insert(key) { continue; }
        solids.push(Solid { x: i.x, z: i.y, r, soft }); names.push(nml.to_string());
        let boxable = r >= 1.2 && o.mesh.contains_key(nml);
        if boxable && !tilted {
            let m = &o.mesh[nml];
            let psi = i.yaw; let (c, sn) = (crate::cos(psi), crate::sin(psi));
            let (wx, wz) = ((m.lxmx - m.lxmn) as f64, (m.lzmx - m.lzmn) as f64);
            if wx.max(wz) > 16.0 && m.parts.iter().map(|p| p.pos.len()).sum::<usize>() > 0 && m.parts.len() >= 2 {
                let mut nb = 0;
                for pp in &m.parts {
                    let (mut xl, mut xh, mut zl, mut zh) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
                    for v in &pp.pos { xl = xl.min(v[0]); xh = xh.max(v[0]); zl = zl.min(v[2]); zh = zh.max(v[2]); }
                    if !(xl.is_finite() && zl.is_finite()) { continue; }
                    let (hx, hz) = ((xh as f64 - xl as f64) / 2.0, (zh as f64 - zl as f64) / 2.0);
                    if hx.min(hz) < 0.25 || hx.max(hz) > 60.0 { continue; }
                    let (clx, clz) = ((xh as f64 + xl as f64) / 2.0, (zh as f64 + zl as f64) / 2.0);
                    let ent = (i.x + c * clx + sn * clz, i.y + sn * clx - c * clz);
                    if covers(ent.0, ent.1, hx, hz, psi) { continue; }
                    if nb == 0 { let l = solids.len() - 1; solids[l] = Solid { x: ent.0, z: ent.1, r, soft }; boxes.push(Some((hx, hz, psi))); }
                    else { solids.push(Solid { x: ent.0, z: ent.1, r, soft }); names.push(nml.to_string()); boxes.push(Some((hx, hz, psi))); }
                    nb += 1;
                }
                if nb == 0 { boxes.push(None); }
            } else {
                let (hx, hz) = (wx / 2.0, wz / 2.0);
                let (clx, clz) = (((m.lxmx + m.lxmn) as f64) / 2.0, ((m.lzmx + m.lzmn) as f64) / 2.0);
                let (bcx, bcz) = (i.x + c * clx + sn * clz, i.y + sn * clx - c * clz);
                if hx < 0.15 && hz < 0.15 { boxes.push(None); }
                else if covers(bcx, bcz, hx, hz, psi) { boxes.push(None); }
                else { let l = solids.len() - 1; solids[l] = Solid { x: bcx, z: bcz, r, soft }; boxes.push(Some((hx, hz, psi))); }
            }
        } else { boxes.push(None); }
    }
    if !rules.roadhat_is_terrain0 {
        for k in 0..solids.len() {
            if boxes[k].is_some() { continue; }
            let s = solids[k]; let r2 = disc_clear_radius(g, rules.roadhat, rules.roadhat_is_terrain0, s.x, s.z, s.r);
            if r2 < s.r - 0.05 { solids[k].r = if r2 < 0.5 { -1000.0 } else { r2 }; }
        }
    }
    BuiltSolids { solids, boxes, names }
}
