// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ground::{Ground, Tape};
use racer_data::parse3do::{parse_3do, ParseOpts};
use racer_data::trackbuild::MeshTri;
use racer_data::{dat, trk};
use racer_glue::ground::PlayerGround;
use racer_glue::tab::Tab;
use std::path::{Path, PathBuf};

fn same(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }

fn dat_path(root: &Path, track: &str) -> Result<PathBuf, String> {
    let dir = root.join(track);
    std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.map(|e| e.unwrap().path())
        .find(|p| p.file_name().unwrap().to_string_lossy().to_lowercase() == format!("{track}.dat")).ok_or_else(|| format!("no {track}.dat in {}", dir.display()))
}

fn track_files(root: &Path, track: &str) -> Result<(racer_data::dat::Dat, racer_data::parse3do::Parsed), String> {
    let d = dat::parse_dat(&dat_path(root, track)?, false)?;
    let b = d.file(format!("{track}.3do").as_bytes()).ok_or("no .3do")?;
    let parsed = racer_data::parse3do::parse_3do_bytes(b, &PathBuf::from(format!("/dev/null/{track}.3do")), &ParseOpts::default());
    Ok((d, parsed?))
}
fn mesh_of(parsed: &racer_data::parse3do::Parsed) -> Vec<MeshTri> { parsed.mesh.tris.iter().map(|t| MeshTri { p: t.p, tex: t.tex.clone() }).collect() }

pub fn aligned_from_data(root: &Path, track: &str) -> Result<Vec<(f64, f64)>, String> {
    let (d, parsed) = track_files(root, track)?;
    aligned_of(&d, &mesh_of(&parsed), track == "monza", track)
}
fn aligned_of(d: &racer_data::dat::Dat, mesh: &[MeshTri], monza: bool, track: &str) -> Result<Vec<(f64, f64)>, String> {
    use racer_data::trackbuild::{align_centreline, build_hat, HatOpts};
    let road_pred = |lt: &str| lt.contains("asp") || lt.starts_with("groove") || lt.starts_with("kerb");
    let excl: std::collections::HashSet<String> = ["br_under", "villone"].iter().map(|s| s.to_string()).collect();
    let ex = |lt: &str| !racer_glue::build::road_tex(lt);
    let hat = build_hat(mesh, &HatOpts { exclude: excl, exclude_pred: Some(&ex), drop_overpass: monza, road_pred: if monza { Some(&road_pred) } else { None }, ..Default::default() })?;
    let cl = trk::trk_centreline(d.file(format!("{track}.trk").as_bytes()).ok_or("no .trk")?, 20, true)?;
    let a0 = align_centreline(&cl, &hat);
    let re = racer_ai::recentre::recentre_on_road(&a0, &hat, 4);
    Ok(racer_ai::recentre::smooth_recentre(&a0, &re, &hat))
}

pub fn rebuilt(root: &Path, track: &str, tab: &Tab, aligned: Option<Vec<(f64, f64)>>) -> Result<racer_glue::ground::Ground, String> {
    let (d, parsed) = track_files(root, track)?;
    let mesh = mesh_of(&parsed);
    let cfg = tab.cfg();
    let aligned = match aligned { Some(a) => a, None => aligned_of(&d, &mesh, cfg.monza, track)? };
    let tdo = d.file(format!("{track}.3do").as_bytes()).ok_or("no .3do")?;
    let (_t0, terrain) = racer_glue::build::terrain_from_mesh_with(&mesh, &parsed.bandtag, cfg.monza, &aligned, if track == "nurburg" { Some((tdo, &d)) } else { None });
    let roadhat = racer_glue::build::road_hat(&mesh, cfg.monza);
    let kerbhat = racer_glue::build::kerb_hat(&mesh);
    let alt = trk::trk_altitude(d.file(format!("{track}.trk").as_bytes()).ok_or("no .trk")?)?;
    Ok(racer_glue::ground::Ground::build(cfg, terrain, &aligned, alt, roadhat, kerbhat, if tab.0.contains_key("objground") { tab.tris("objground") } else { None }, 1))
}

pub struct GlueGround {
    g: racer_glue::ground::Ground, solids: Option<racer_glue::walls::Solids>, cc: racer_glue::walls::ContactCfg, pl: PlayerGround, car: usize, tape: Option<Tape>, pub fallback: bool,
    walls: Option<racer_glue::classic::ClassicWalls>,
    cwtab: Option<racer_glue::classicwall::WallTable>, obs: Option<racer_glue::obstacles::Obstacles>,
    fence: racer_glue::walls::FenceState,
    classic: bool, cwst: racer_glue::classicwall::CwState, obs_prev: (f64, f64), near: bool,
    pub asked: Vec<u64>, pub fair: Vec<u64>, pub differ: Vec<u64>, pub first_diff: Option<(usize, usize)>, frame: usize,
}

impl GlueGround {
    pub fn load(root: &Path, track: &str, tab_path: &Path, tape: Option<Tape>, fallback: bool) -> Result<GlueGround, String> { GlueGround::load_with(root, track, tab_path, tape, fallback, false) }
    pub fn load_with(root: &Path, track: &str, tab_path: &Path, tape: Option<Tape>, fallback: bool, rebuild_aligned: bool) -> Result<GlueGround, String> {
        racer_glue::set_hypot_fma(false);
        let tab = Tab::read(tab_path)?;
        let walls = (|| -> Result<racer_glue::classic::ClassicWalls, String> {
            let td = racer_glue::build::TrackData::load(root, track)?;
            let (a0, al) = racer_glue::build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, tab.cfg().monza)?;
            Ok(racer_glue::classic::ClassicWalls::new(&a0, &al)) })().ok();
        let cwtab = if tab.0.contains_key("cw.cfg") { Some(racer_glue::classicwall::WallTable::from_tab(&tab)) } else { None };
        let solids = if tab.0.contains_key("solids") { Some(tab.solids()) } else { None };
        let obs = match (&solids, &cwtab) { (Some(sc), Some(w)) => racer_glue::obstacles::Obstacles::from_tab(&tab, sc.cfg.carlf, sc.cfg.carw, w.pen), _ => None };
        Ok(GlueGround { walls, cwtab, obs, fence: Default::default(), classic: false, cwst: Default::default(), obs_prev: (f64::NAN, f64::NAN), near: true, g: rebuilt(root, track, &tab, if rebuild_aligned { None } else if tab.0.contains_key("aligned") { Some(tab.v("aligned").chunks_exact(2).map(|c| (c[0], c[1])).collect()) } else { None })?, solids, cc: if tab.0.contains_key("contactcfg") { tab.contact_cfg() } else { Default::default() }, pl: PlayerGround::default(), car: 0, tape, fallback, asked: vec![0; 16], fair: vec![0; 16], differ: vec![0; 16], first_diff: None, frame: 0 })
    }
}

impl GlueGround {
    pub fn from_glue(root: &Path, track: &str, glue: &Path) -> Result<GlueGround, String> {
        racer_glue::set_hypot_fma(false);
        let tg = racer_glue::trackglue::TrackGlue::load_built(root, track, glue)?;
        Ok(GlueGround::from_trackglue(tg))
    }
    pub fn from_trackglue(tg: racer_glue::trackglue::TrackGlue) -> GlueGround {
        GlueGround { walls: Some(tg.classic), cwtab: tg.walls, obs: tg.obstacles, fence: Default::default(), classic: false, cwst: Default::default(), obs_prev: (f64::NAN, f64::NAN), near: true,
            g: tg.ground, solids: Some(tg.solids), cc: tg.contact, pl: PlayerGround::default(), car: 0, tape: None, fallback: false,
            asked: vec![0; 16], fair: vec![0; 16], differ: vec![0; 16], first_diff: None, frame: 0 }
    }
    pub fn tables(&self) -> &racer_glue::ground::Ground { &self.g }
    pub fn rest_clearance(&self, x: f64, z: f64, th: f64) -> f64 {
        let mut g = f64::INFINITY;
        if let (Some(w), Some(t), Some(s)) = (self.walls.as_ref(), self.cwtab.as_ref(), self.solids.as_ref()) {
            let phys = racer_glue::classicwall::ClassicWallsPhys { frame: w, table: t, carlf: s.cfg.carlf, carw: s.cfg.carw };
            let r = phys.gaps(&mut Default::default(), x, z, th);
            g = racer_glue::min(g, racer_glue::min(r.glo, racer_glue::min(r.ghi, r.gend)));
        }
        if let Some(s) = self.solids.as_ref() { for k in 0..s.solids.len() { g = racer_glue::min(g, s.car_gap(x, z, th, k).0); } }
        if let Some(o) = self.obs.as_ref() { for i in o.near(x, z) { if o.kind[i] != racer_glue::obstacles::ObsKind::Soft { g = racer_glue::min(g, o.gap(i, x, z, th, f64::NAN, f64::NAN).0); } } }
        g
    }
    pub fn solids(&self) -> Option<&racer_glue::walls::Solids> { self.solids.as_ref() }
}

impl Ground for GlueGround {
    fn ai_solid_hit(&self, x: f64, z: f64, th: f64, v: f64, wv: (f64, f64)) -> Option<([f64; 3], f64, bool, bool)> {
        let s = self.solids.as_ref()?;
        let h = match self.walls.as_ref() { Some(w) => s.solid_hit(x, z, th, v, wv, true, &w.rail_hook(s, x, z))?, None => s.solid_hit(x, z, th, v, wv, false, &|_| None)? };
        let (o, cl, crash) = s.ai_hit_scale(h);
        let soft = s.nearest(x, z, th).is_some_and(|k| s.solids[k].soft);
        Some(([o[0], o[1], o[2]], cl, crash && !soft, soft))
    }
    fn player_contact(&mut self, x: f64, z: f64, th: f64, dt: f64, wv: (f64, f64)) -> Option<[f64; 6]> {
        let s = self.solids.as_ref()?;
        let [mut cfx, mut cfy, mut cmz, mut cpk, mut chard, mut cclose] = match self.walls.as_ref() { Some(w) => s.solid_contact(&self.cc, x, z, th, dt, wv, &w.rail_hook(s, x, z)), None => s.solid_contact(&self.cc, x, z, th, dt, wv, &|_| None) };
        if std::env::var("RACER_SESSION_WBDBG").is_ok() && (x + 278.78).abs() < 0.3 && (z - 259.5).abs() < 0.3 { eprintln!("      [pc] x {x:?} z {z:?} th {th:?} wv {wv:?} dt {dt:?} -> solids {:?}", [cfx, cfy, cmz, cpk, chard, cclose]); }
        if self.classic {
            let (mut gfx, mut gfy, mut gmz, mut gpk, mut ghd, mut gcl) = (0.0, 0.0, 0.0, 0.0f64, 0.0f64, 0.0f64);
            if let (Some(w), Some(t)) = (self.walls.as_ref(), self.cwtab.as_ref()) {
                let phys = racer_glue::classicwall::ClassicWallsPhys { frame: w, table: t, carlf: s.cfg.carlf, carw: s.cfg.carw };
                let g = phys.gaps(&mut self.cwst, x, z, th);
                self.near = racer_glue::min(racer_glue::min(g.glo, g.ghi), g.gend) < 2.0;
                if !self.near && g.lo < g.lat && g.lat < g.hi { self.cwst.prev = g.lat; }
                for (gap, (nx, nz)) in [(g.glo, g.nlo), (g.ghi, g.nhi), (g.gend, g.nend)] {
                    if gap >= 0.0 { continue; }
                    let vn = wv.0 * nx + wv.1 * nz;
                    let (a, b, c) = self.cc.contact_force(-gap, nx, nz, vn, th, false, dt);
                    gfx += a; gfy += b; gmz += c; gpk = racer_glue::max(gpk, racer_glue::hypot(a, b)); gcl = racer_glue::max(gcl, -vn);
                }
                ghd = gpk;
                if let Some(o) = self.obs.as_ref() {
                    let (a, near_o) = o.contact(&self.cc, x, z, th, dt, wv, self.obs_prev);
                    if near_o { self.near = true; }
                    gfx += a[0]; gfy += a[1]; gmz += a[2]; gpk = racer_glue::max(gpk, a[3]); ghd = racer_glue::max(ghd, a[4]); gcl = racer_glue::max(gcl, a[5]);
                }
            }
            if gpk > 0.0 {
                let (c_, s_) = (racer_glue::cos(th), racer_glue::sin(th));
                let (a, b, sc) = self.cc.cap_total_contact(cfx + gfx, cfy + gfy, wv.0 * c_ + wv.1 * s_, -wv.0 * s_ + wv.1 * c_, dt);
                cfx = a; cfy = b; cmz = (cmz + gmz) * sc; cpk = racer_glue::max(cpk, gpk); chard = racer_glue::max(chard, ghd); cclose = racer_glue::max(cclose, gcl);
            }
        }
        Some([cfx, cfy, cmz, cpk, chard, cclose])
    }
    fn wreck_step(&mut self, ws: &mut crate::ground::WreckState, brake: f64, dt: f64) -> Option<racer_glue::wreck::Writeback> {
        use racer_glue::wreck::*;
        let sc = self.solids.as_ref()?;
        let gdt = if dt > 1e-4 { dt } else { 1.0 / 60.0 };
        let theta = ws.theta;
        let b = ws.body.as_mut()?;
        b.brake = racer_glue::clamp(brake, 0.0, 1.0);
        let pl = {
            let (g, p) = (&self.g, &mut self.pl);
            let mut hq = |x: f64, z: f64| { let y = g.groundz_phys(p, x, -z) as f64; if y > -900.0 { y } else { f64::NAN } };
            fit_plane(&mut hq, b.p[0], b.p[2], 1.5)
        };
        let pl = if pl.h0.is_finite() && pl.gx.is_finite() && pl.gz.is_finite() { ws.plane = pl; pl } else { ws.plane };
        let (gx, gz) = (b.p[0], -b.p[2]);
        let gaps = match (self.classic, self.walls.as_ref(), self.cwtab.as_ref()) {
            (true, Some(w), Some(t)) => Some(racer_glue::classicwall::ClassicWallsPhys { frame: w, table: t, carlf: sc.cfg.carlf, carw: sc.cfg.carw }.gaps(&mut self.cwst, gx, gz, theta)),
            _ => None };
        let walls = wreck_walls(b.p, theta, gaps.as_ref(), sc);
        let th = terrain_query(&self.g);
        let gr = GroundRef::Terrain(Terrain { h: &th, plane: pl });
        step(b, gdt, &gr, &walls);
        let mut w = writeback(b);
        if let (true, Some(f), Some(t)) = (self.classic, self.walls.as_ref(), self.cwtab.as_ref()) {
            let phys = racer_glue::classicwall::ClassicWallsPhys { frame: f, table: t, carlf: sc.cfg.carlf, carw: sc.cfg.carw };
            let car = clamp_body(b, &w, &mut self.cwst, &phys, self.obs.as_ref().map(|o| (o, &mut self.obs_prev)));
            w.x = car.x; w.z = car.z;
            w.v = racer_glue::hypot(b.v[0], b.v[2]); w.wvx = b.v[0]; w.wvz = -b.v[2];
        }
        ws.wv = (w.wvx, w.wvz);
        Some(w)
    }
    fn fence(&mut self, x: f64, z: f64, v: f64, th: f64, dt: f64, wv: (f64, f64), wrecked: bool, runoff_lat: f64) -> Option<[f64; 4]> {
        let g = &self.g;
        let hr = g.trksurf.hat(x, z, g.cfg.polyline);
        let i = racer_glue::walls::FenceIn { ontrack: self.pl.on_track, hr_found: hr.found, hr_lateral: hr.lateral, runoff_lat, x, z, v, th, dt, wv, wrecked, ffb: 0.0 };
        let (_ffb, _seal) = self.cc.fence_step(g.cfg.road_halfw, &mut self.fence, &i);
        if std::env::var("RACER_SESSION_WBDBG").is_ok() && (6818..6826).contains(&self.frame) { eprintln!("      [fence] frame {} x {x:.3} z {z:.3} ontrack {} found {} lat {:.2} runoff {runoff_lat:.2} gx {:.3} gz {:.3} bnd {:?}", self.frame, self.pl.on_track, hr.found, hr.lateral, self.fence.gx, self.fence.gz, self.fence.bnd); }
        let b = &self.fence.bnd;
        Some([b[0], b[1], b[2], b[3]])
    }
    fn fence_normal(&self) -> (f64, f64) { (self.fence.bnd[7], self.fence.bnd[8]) }
    fn hard_solids_near(&self, x: f64, z: f64, within: f64) -> Vec<(f64, f64)> {
        let Some(sc) = self.solids.as_ref() else { return Vec::new() };
        (0..sc.solids.len()).filter(|&k| !sc.solids[k].soft).filter_map(|k| { let (g, nx, nz) = sc.solid_gap(x, z, k); (g < within).then_some((nx, nz)) }).collect()
    }
    fn lap_length(&self) -> Option<f64> { Some(self.g.trksurf.lap_length) }
    fn classic_frame(&self) -> Option<(&racer_glue::classic::ClassicWalls, &racer_glue::classicwall::WallTable)> { Some((self.walls.as_ref()?, self.cwtab.as_ref()?)) }
    fn set_classic(&mut self, on: bool) { self.classic = on && self.cwtab.is_some(); }
    fn classicw_teleported(&mut self) { self.cwst = Default::default(); self.obs_prev = (f64::NAN, f64::NAN); }
    fn player_clamp(&mut self, car: &mut racer_glue::classicwall::CwCar) -> bool {
        if !self.classic { return false; }
        let (Some(w), Some(t), Some(s)) = (self.walls.as_ref(), self.cwtab.as_ref(), self.solids.as_ref()) else { return false };
        if !self.near { if self.obs.is_some() { self.obs_prev = (car.x, car.z); } return false; }
        let phys = racer_glue::classicwall::ClassicWallsPhys { frame: w, table: t, carlf: s.cfg.carlf, carw: s.cfg.carw };
        let before = *car; let mut pushed = 0;
        for _ in 0..2 {
            pushed += phys.clamp(&mut self.cwst, car);
            if let Some(o) = self.obs.as_ref() { pushed += o.clamp(&mut self.obs_prev, car); }
        }
        pushed > 0 && (car.x != before.x || car.z != before.z || car.u != before.u || car.v != before.v)
    }
    fn wheel_mus(&self, cx: f64, cz: f64, th: f64) -> Option<[f64; 4]> {
        let g = &self.g;
        let hc = g.trksurf.hat(cx, cz, g.cfg.polyline);
        if !(hc.found && hc.lateral.abs() > g.cfg.road_halfw - 1.2) { return Some([1.0; 4]); }
        let (c, s) = (racer_glue::cos(th), racer_glue::sin(th));
        Some([g.wheel_mu(cx, cz, c, s, 1.314, 0.75), g.wheel_mu(cx, cz, c, s, 1.314, -0.75), g.wheel_mu(cx, cz, c, s, -1.096, 0.75), g.wheel_mu(cx, cz, c, s, -1.096, -0.75)])
    }
    fn loose_z(&self, x: f64, z: f64) -> f64 { let h = self.g.terrain.hat3d(x, z, f64::INFINITY); if h.2 && h.0 > -900.0 { h.0 } else { 0.0 } }
    fn on_road(&self, cx: f64, cz: f64, th: f64) -> Option<bool> { Some(self.g.wheel_mu(cx, cz, racer_glue::cos(th), racer_glue::sin(th), 0.0, 0.0) >= 1.0) }
    fn resync_player(&mut self, zref: f64) { self.pl.player_g = f64::NAN; self.pl.last_z = zref; }
    fn set_player_heading(&mut self, hdg: f64) { self.pl.hdg = hdg; }
    fn begin(&mut self, frame: usize, car: usize) { self.car = car; self.frame = frame; if let Some(t) = self.tape.as_mut() { t.begin(frame, car); } }
    fn z(&mut self, x: f64, z: f64) -> f64 {
        let r = if self.car == 0 { self.g.groundz_phys(&mut self.pl, x, z) as f64 } else { self.g.groundz_ai(x, z) as f64 };
        let Some(t) = self.tape.as_mut() else { return r };
        let m0 = t.mismatches();
        let a = t.z(x, z);
        let pos_ok = t.mismatches() == m0;
        let c = self.car.min(15);
        self.asked[c] += 1;
        if pos_ok { self.fair[c] += 1; }
        if pos_ok && !same(r, a) {
            self.differ[c] += 1; if self.first_diff.is_none() { self.first_diff = Some((self.frame, self.car)); }
            if self.fallback {
                if self.car == 0 { self.pl.player_g = a; self.pl.last_z = a; }
                return a;
            }
        }
        r
    }
    fn report(&self) -> String {
        let a: u64 = self.asked.iter().sum(); let f: u64 = self.fair.iter().sum(); let d: u64 = self.differ.iter().sum();
        format!("glue ground: {a} answers, {f} at the position Julia asked, of which {d} differ from Julia's (you: {} of {}; AI cars: {} of {}); first differing at {:?} (frame, car)", self.differ[0], self.fair[0], d - self.differ[0], f - self.fair[0], self.first_diff)
    }
    fn mismatches(&self) -> (u64, u64) { self.tape.as_ref().map_or((0, 0), |t| t.mismatches()) }
}
