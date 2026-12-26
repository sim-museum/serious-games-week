// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::objects::{self, Files, Flags, Objects, Rules, M4};
use crate::{build, ground::Ground};
use racer_data::trackobjs::ObjInst;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct SpriteInst { pub name: String, pub tex: String, pub pos: [f32; 3], pub w: f32, pub h: f32, pub cross: Option<[f32; 6]>,
    pub node: i64 }

pub struct Placement { pub objects: Vec<(String, M4)>,
    pub nodes: Vec<i64>, pub sprites: Vec<SpriteInst>, pub stats: String, pub lap: std::collections::HashMap<String, (f64, f64)> }

pub fn billboard_stub(b: &[u8]) -> (f32, f32, Vec<String>) {
    let u32_at = |o: i64| -> u32 { if o < 0 || o as usize + 4 > b.len() { 0 } else { let o = o as usize; u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) } };
    let f32_at = |o: i64| f32::from_bits(u32_at(o));
    let (mut xyz, mut strn, mut nv, mut strnsz, mut prim, mut primsz) = (0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
    let mut o = 12i64;
    while o + 12 <= b.len() as i64 {
        let t = &b[o as usize..o as usize + 4];
        let sz = u32_at(o + 8) as i64;
        let d = o + 12;
        match t { b"SZYX" => { xyz = d; nv = sz / 16; } b"NRTS" => { strn = d; strnsz = sz; } b"MIRP" => { prim = d; primsz = sz; } _ => {} }
        o = d + sz;
        o += (4 - o % 4) % 4;
    }
    let (mut zmn, mut zmx, mut xmn, mut xmx, mut ymn, mut ymx) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
    for k in 0..nv {
        let (x, y, z) = (f32_at(xyz + k * 16 + 4), f32_at(xyz + k * 16 + 8), f32_at(xyz + k * 16 + 12));
        zmn = zmn.min(z); zmx = zmx.max(z); xmn = xmn.min(x); xmx = xmx.max(x); ymn = ymn.min(y); ymx = ymx.max(y);
    }
    let zext = if nv > 0 { zmx - zmn } else { 0.0 };
    let hext = if nv > 1 { (xmx - xmn).max(ymx - ymn) } else { 0.0 };
    let mut sprh = 0.0f32;
    if zext <= 0.5 && prim > 0 {
        let mut q = prim;
        while q <= prim + primsz - 24 {
            if u32_at(q) == 3 && (u32_at(q + 8) == 0xFFFF_FFFF || (u32_at(q + 4) == 0 && u32_at(q + 12) == 0 && u32_at(q + 20) == 65536)) {
                let hh = f32_at(q + 16);
                if hh.is_finite() && 0.5 < hh && hh < 200.0 { sprh = hh; break; }
            }
            q += 4;
        }
    }
    let height = if zext > 0.5 { zext } else if sprh > 0.0 { sprh } else { 2.5 };
    let width = if hext > 0.5 { hext } else { 0.0 };
    let mut strs: Vec<String> = Vec::new();
    let mut cur: Vec<u8> = Vec::new();
    for i in strn..strn + strnsz {
        let c = b[i as usize];
        if c == 0xFF { break; }
        if c == 0 { strs.push(String::from_utf8_lossy(&cur).into_owned()); cur.clear(); } else { cur.push(c); }
    }
    if !cur.is_empty() { strs.push(String::from_utf8_lossy(&cur).into_owned()); }
    (height, width, strs)
}

fn bush_name(nm: &str) -> bool { ["strauch", "bush", "busch", "shrub", "hecke", "hedge"].iter().any(|p| nm.contains(p)) }
const WIDE_PANEL: f32 = 30.0;

pub fn view_placement(data_root: &Path, track: &str) -> Result<Placement, String> {
    let td = build::TrackData::load(data_root, track)?;
    let flags = Flags::for_dir(track);
    let roadhat = build::road_hat(&td.mesh, flags.monza);
    let kerbhat = build::kerb_hat(&td.mesh);
    let cfg = crate::ground::GroundCfg { monza: flags.monza, roadhat_is_terrain0: roadhat.is_none(), ..Default::default() };
    let alt = racer_data::trk::trk_altitude(&td.trk)?;
    let (_a0, aligned) = build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, flags.monza)?;
    let (_t0, terrain) = td.terrain(flags.monza, &aligned);
    let t0 = build::terrain0(&td.mesh, &td.bandtag, flags.monza);
    let ground = Ground::build(cfg, terrain, &aligned, alt, roadhat, kerbhat, None, 1);
    let curved = build::curved_mesh(&td.mesh, &td.bandtag, flags.monza, &aligned);
    let (mut zlo, mut zhi) = (f32::INFINITY, f32::NEG_INFINITY);
    for t in &curved { for p in &t.p { zlo = zlo.min(p[2]); zhi = zhi.max(p[2]); } }
    let files = Files::open(&data_root.join(track))?;
    let objs = Objects::load(&files, &td.tdo, flags, &ground, &aligned, (zlo, zhi));
    let roadhat_ref = ground.roadhat.as_ref().unwrap_or(&t0);
    let rules = Rules { o: &objs, g: &ground, roadhat_is_terrain0: ground.roadhat.is_none(), roadhat: roadhat_ref };
    let drawn = objs.drawn(&rules, &aligned, &files);
    let objects: Vec<(String, M4)> = drawn.iter().map(|d| (objs.insts[d.idx].name.clone(), d.m)).collect();
    let nodes: Vec<i64> = drawn.iter().map(|d| objs.insts[d.idx].node).collect();
    let mut sprites: Vec<SpriteInst> = Vec::new();
    let (mut n_stub, mut n_notex) = (0usize, 0usize);
    let (mut set_down, mut unsunk) = (0usize, 0usize);
    let halfw = if flags.nurb { 5.0 } else { 9.0 };

    for i in &objs.insts {
        let Some(st) = objs.stubs.get(&i.name) else { continue };
        n_stub += 1;
        let dbg = std::env::var_os("RV_LIST_SPRITES").is_some();
        if dbg { eprintln!("spr {} at ({:.0}, {:.0}) h {} wid {} dropi {} onground {} onroad {}", i.name, i.x, i.y, st.h, st.wid, rules.dropi(i), objs.onground(&ground, i), rules.on_road(i.x, i.y, halfw)); }
        let Some((tex, tw, th)) = st.pick.clone() else { n_notex += 1; continue };
        if rules.dropi(i) { continue; }
        if !objs.onground(&ground, i) { continue; }
        if flags.nurb && i.name == "fake" { continue; }
        if rules.on_road(i.x, i.y, if rules.spaflags_keep_pub(i) { 6.0 } else { halfw }) { continue; }
        if objects::standcrowd(&i.name) {
            let hr = ground.trksurf.hat(i.x, i.y, ground.cfg.polyline);
            if hr.found {
                let reach = (st.wid.max(0.0) as f64 / 2.0) * (i.yaw - (-hr.perp[1]).atan2(hr.perp[0])).sin().abs();
                if hr.lateral.abs() - reach < 9.0 + 1.5 { continue; }
            }
        }
        let gz = objs.ploz(&ground, &aligned, i);
        let w = if st.wid > 0.0 { st.wid } else { st.h * tw / th.max(1.0) };
        if w > WIDE_PANEL { continue; }
        let mut pos = [i.x as f32, gz, (-i.y) as f32];
        let g = ground.terrain.hat3d(pos[0] as f64, -(pos[2] as f64), f64::INFINITY);
        if g.2 {
            let lift = pos[1] as f64 - g.0;
            if flags.nurb && -30.0 < lift && lift < -2.0 { pos[1] = g.0 as f32; unsunk += 1; }
            else if 0.5 < lift && lift < 30.0 { pos[1] = g.0 as f32; set_down += 1; }
        }
        let mut cross = None;
        if flags.nurb && st.h < 3.0 && bush_name(&i.name) {
            let (x, y) = (pos[0] as f64, -(pos[2] as f64)); let hw = 0.5 * w as f64;
            let hr = ground.trksurf.hat(x, y, ground.cfg.polyline);
            if hr.found && hr.lateral.abs() < 4.5 + hw + 3.0 && hr.lateral.abs() - hw >= 5.0 {
                let ha = ground.trksurf.hat(x + 0.5, y, ground.cfg.polyline); let hb = ground.trksurf.hat(x, y + 0.5, ground.cfg.polyline);
                let gx = if ha.found { (ha.lateral - hr.lateral) / 0.5 } else { 0.0 };
                let gy = if hb.found { (hb.lateral - hr.lateral) / 0.5 } else { 0.0 };
                let gn = crate::hypot(gx, gy);
                if gn > 0.2 {
                    let (nx, ny) = (gx / gn, gy / gn);
                    cross = Some([(x + 10.0 * nx) as f32, pos[1], (-(y + 10.0 * ny)) as f32, (x - 10.0 * ny) as f32, pos[1], (-(y + 10.0 * nx)) as f32]);
                }
            }
        }
        sprites.push(SpriteInst { name: i.name.clone(), tex, pos, w, h: st.h, cross, node: i.node });
    }
    let stats = format!("{} meshed objects kept of {} placements; {} sprite stubs, {} without a picture, {} sprites kept ({} set down, {} raised)", objects.len(), objs.insts.len(), n_stub, n_notex, sprites.len(), set_down, unsunk);
    Ok(Placement { objects, nodes, sprites, stats, lap: objs.lap.clone() })
}

#[allow(dead_code)]
fn _use(_: &ObjInst, _: &objects::Objects) {}
