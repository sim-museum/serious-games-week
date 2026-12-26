// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ground::*;
use racer_data::surface::TrackSurface;
use racer_data::trihat::{Tri, TriangleHAT};
use racer_data::trk::TrkAlt;
use crate::walls::{ContactCfg, Solid, Solids, WallCfg};
use std::collections::HashMap;
use std::path::Path;

pub struct Tab(pub HashMap<String, Vec<f64>>);

impl Tab {
    pub fn read(p: &Path) -> Result<Tab, String> {
        let d = std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
        let mut m = HashMap::new(); let mut o = 0;
        while o < d.len() {
            let nl = u32::from_le_bytes(d[o..o + 4].try_into().unwrap()) as usize; o += 4;
            let name = String::from_utf8_lossy(&d[o..o + nl]).into_owned(); o += nl;
            let n = u64::from_le_bytes(d[o..o + 8].try_into().unwrap()) as usize; o += 8;
            let v: Vec<f64> = d[o..o + 8 * n].chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect(); o += 8 * n;
            m.insert(name, v);
        }
        Ok(Tab(m))
    }
    pub fn v(&self, k: &str) -> &[f64] { self.0.get(k).unwrap_or_else(|| panic!("table {k} missing")) }
    pub fn s(&self, k: &str) -> f64 { self.v(k)[0] }
    pub fn tris(&self, k: &str) -> Option<TriangleHAT> {
        let v = self.v(k); if v.is_empty() { return None; }
        let t: Vec<Tri> = v.chunks_exact(9).map(|c| Tri { a: [c[0], c[1], c[2]], b: [c[3], c[4], c[5]], c: [c[6], c[7], c[8]] }).collect();
        Some(TriangleHAT::new(t, self.s(&format!("{k}.cell"))).unwrap())
    }
    pub fn pts3(&self, k: &str) -> Vec<[f64; 3]> { self.v(k).chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect() }
    pub fn surface(&self, k: &str) -> TrackSurface { TrackSurface::new(self.pts3(&format!("{k}.pos")), 9.0, self.s(&format!("{k}.cell"))).unwrap() }
    pub fn cfg(&self) -> GroundCfg {
        let c = self.v("cfg"); let b = |i: usize| c[i] != 0.0;
        GroundCfg { road_lat: c[0], blend: c[1], mesh_smooth: c[2], stencil_guard: b(3), ledge_guard: b(4), ground_smooth: c[5], step_guard_on: b(6), wall_climb: c[7],
            monza: b(8), kerb_amp: c[9], kerb_wave: c[10], road_rough: c[11], road_halfw: c[12], tarmac_mu: b(13), grass_mu: c[14], lat_smooth: b(15),
            roadhat_is_terrain0: b(16), polyline: false }
    }
    pub fn ground(&self, alt: TrkAlt) -> Ground {
        let ca = self.v("trk_cal"); let n = self.s("trk_corr.n") as usize;
        let g_plain = self.v("cfg")[17] != 0.0;
        Ground {
            cfg: self.cfg(), terrain: self.tris("terrain").unwrap(), roadhat: self.tris("roadhat"), kerbhat: self.tris("kerbhat"), objground: self.tris("objground"),
            trksurf: self.surface("trksurf"), trksurf_g: if g_plain { self.surface("trksurf") } else { self.surface("trksurf_g") },
            g_d: self.v("trksurf_g_d").to_vec(), g_k: self.s("trksurf_g_k"), alt,
            cal: TrkCal { on: ca[0] != 0.0, sign: ca[1], off: ca[2], sscale: self.s("trk_sscale") },
            corr_on: self.s("trk_corr_on") != 0.0, corr: Corr { ds: self.s("trk_corr.ds"), n, t: self.v("trk_corr.t").to_vec(), cf: self.v("trk_corr.cf").to_vec() },
            laplen: self.s("laplen"),
        }
    }
    pub fn solids(&self) -> Solids {
        let c = self.v("wallcfg");
        let solids: Vec<Solid> = self.v("solids").chunks_exact(4).map(|q| Solid { x: q[0], z: q[1], r: q[2], soft: q[3] != 0.0 }).collect();
        let boxes = self.v("solidbox").chunks_exact(4).map(|q| if q[0] != 0.0 { Some((q[1], q[2], q[3])) } else { None }).collect();
        Solids { cfg: WallCfg { carhalf: c[0], carw: c[1], carlf: c[2], car_circle: c[3] != 0.0, railside: c[4] != 0.0, classicw_on: c[5] != 0.0, hit_out_ms: c[6], hit_e: c[7] },
                 solids, boxes, rail_lo: c[8] as usize, rail_hi: c[9] as usize }
    }
    pub fn contact_cfg(&self) -> ContactCfg {
        let c = self.v("contactcfg");
        ContactCfg { spring_dmax: c[0], vn_out_max: c[1], dvmax: c[2], dvmax_soft: c[3], soft_override: c[4], fence: c[5], fence_grace: c[6], fence_far: c[7], runoff_w: c[8], elastic_wall: c[9] != 0.0 }
    }

    pub fn write(path: &Path, secs: &[(&str, &[f64])]) -> Result<(), String> {
        let mut out = Vec::new();
        for (name, v) in secs {
            out.extend_from_slice(&(name.len() as u32).to_le_bytes()); out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(&(v.len() as u64).to_le_bytes()); for x in v.iter() { out.extend_from_slice(&x.to_le_bytes()); }
        }
        std::fs::write(path, out).map_err(|e| format!("{}: {e}", path.display()))
    }
    pub fn rail_boxes(&self) -> Vec<f64> {
        let s = self.solids(); let mut v = vec![];
        for k in s.rail_lo.max(1)..=s.rail_hi { let o = s.solids[k - 1]; let b = s.boxes[k - 1].unwrap(); v.extend([o.x, o.z, b.0, b.1, b.2]); }
        v
    }
    pub fn write_glue_data(&self, path: &Path, objground: bool) -> Result<(), String> {
        let rb = self.rail_boxes();
        let mut secs: Vec<(&str, &[f64])> = vec![("rail.boxes", &rb)];
        for k in ["obs.seg", "obs.kind", "obs.c", "obs.grid"] { if let Some(v) = self.0.get(k) { secs.push((k, v)); } }
        if objground { for k in ["objground", "objground.cell"] { if let Some(v) = self.0.get(k) { secs.push((k, v)); } } }
        Tab::write(path, &secs)
    }
}
