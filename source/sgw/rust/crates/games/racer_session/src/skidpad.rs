// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cars::SimCar;
use crate::ground::Ground;
use racer_ai::{cfg::Cfg, racecraft::State};
use racer_sim::world::Input;
use std::path::{Path, PathBuf};

pub const TRACK: &str = "skidpad";
pub fn is_skidpad(track: &str) -> bool { track.eq_ignore_ascii_case(TRACK) }

pub const SPAWN: (f64, f64, f64) = (0.0, 0.0, 0.0);

pub const PIT_HALF: (f64, f64) = (4.0, 2.0);
pub fn in_pit_box(x: f64, z: f64) -> bool { (x - SPAWN.0).abs() <= PIT_HALF.0 && (z - SPAWN.1).abs() <= PIT_HALF.1 }
pub fn pit_cfg() -> racer_race::pit::PitCfg {
    racer_race::pit::PitCfg { pitstop_on: true, pit_secs: 8.0, meatball_min: 0.01, service_s: 8.0, pit_in: f64::NAN, pit_box: f64::NAN, pit_end: f64::NAN, ..Default::default() }
}

pub const RAIL_R: f64 = 50.0;

pub const WALL_R: f64 = 130.0;
pub fn wall_on() -> bool { wall_on_with(std::env::var("RACER_SKIDPAD_NO_WALL").ok().as_deref()) }
pub fn wall_on_with(no_wall: Option<&str>) -> bool { !no_wall.is_some_and(|v| !v.trim().is_empty() && v.trim() != "0") }

#[derive(Clone, Debug)]
pub struct PadWall { pub r: f64, pub cc: racer_glue::walls::ContactCfg, pub carlf: f64, pub carw: f64, pub pen: f64 }
impl PadWall {
    pub fn new(r: f64) -> PadWall {
        let wc = racer_glue::walls::WallCfg::default();
        PadWall { r, cc: racer_glue::walls::ContactCfg::default(), carlf: wc.carlf, carw: wc.carw, pen: racer_glue::wallbuild::PEN }
    }
    pub fn gap(&self, x: f64, z: f64, th: f64) -> (f64, (f64, f64)) {
        let (c, s) = (racer_glue::cos(th), racer_glue::sin(th));
        let (fx, fz, bx, bz) = (x + self.carlf * c, z + self.carlf * s, x - self.carlf * c, z - self.carlf * s);
        let (rf, rb) = (racer_glue::hypot(fx, fz), racer_glue::hypot(bx, bz));
        let (ex, ez, re) = if rf >= rb { (fx, fz, rf) } else { (bx, bz, rb) };
        let n = if re > 1e-9 { (-ex / re, -ez / re) } else { (-1.0, 0.0) };
        (self.r - (re + self.carw), n)
    }
    pub fn reach(&self, x: f64, z: f64, th: f64) -> f64 { self.r - self.gap(x, z, th).0 }
    pub fn clamp(&self, car: &mut racer_glue::classicwall::CwCar) -> u32 {
        let mut n_push = 0;
        for _ in 0..3 {
            let (gap, (nx, nz)) = self.gap(car.x, car.z, car.th);
            if gap >= -self.pen - 0.01 { break; }
            let push = -gap - self.pen;
            let (mut wx, mut wz) = car.world_velocity();
            let vn = wx * nx + wz * nz;
            if vn < 0.0 { wx -= vn * nx; wz -= vn * nz; }
            let (c, s) = (racer_glue::cos(car.th), racer_glue::sin(car.th));
            car.x += push * nx; car.z += push * nz;
            car.u = wx * c + wz * s; car.v = -wx * s + wz * c;
            n_push += 1;
        }
        n_push
    }
}

pub struct PadGround {
    pub wall: Option<PadWall>,
    pub contacts: u64, pub min_gap: f64, pub max_closing: f64, pub clamps: u64,
    near: bool,
}
impl PadGround {
    pub fn new() -> PadGround { PadGround::with_wall(wall_on()) }
    pub fn with_wall(on: bool) -> PadGround { PadGround { wall: on.then(|| PadWall::new(WALL_R)), contacts: 0, min_gap: f64::INFINITY, max_closing: 0.0, clamps: 0, near: false } }
}
impl Default for PadGround { fn default() -> Self { PadGround::new() } }
impl Ground for PadGround {
    fn begin(&mut self, _: usize, _: usize) {}
    fn z(&mut self, _: f64, _: f64) -> f64 { 0.0 }
    fn wheel_mus(&self, _: f64, _: f64, _: f64) -> Option<[f64; 4]> { Some([1.0; 4]) }
    fn on_road(&self, _: f64, _: f64, _: f64) -> Option<bool> { Some(true) }
    fn player_contact(&mut self, x: f64, z: f64, th: f64, dt: f64, wv: (f64, f64)) -> Option<[f64; 6]> {
        let w = self.wall.as_ref()?;
        let (gap, (nx, nz)) = w.gap(x, z, th);
        self.near = gap < 2.0;
        self.min_gap = self.min_gap.min(gap);
        if gap >= 0.0 { return Some([0.0; 6]); }
        let vn = wv.0 * nx + wv.1 * nz;
        let (a, b, c) = w.cc.contact_force(-gap, nx, nz, vn, th, false, dt);
        let pk = racer_glue::hypot(a, b);
        let (cth, sth) = (racer_glue::cos(th), racer_glue::sin(th));
        let (fx, fy, sc) = w.cc.cap_total_contact(a, b, wv.0 * cth + wv.1 * sth, -wv.0 * sth + wv.1 * cth, dt);
        let closing = racer_glue::max(0.0, -vn);
        self.contacts += 1; self.max_closing = self.max_closing.max(closing);
        Some([fx, fy, c * sc, pk, pk, closing])
    }
    fn player_clamp(&mut self, car: &mut racer_glue::classicwall::CwCar) -> bool {
        let Some(w) = self.wall.as_ref() else { return false };
        if !self.near && w.gap(car.x, car.z, car.th).0 >= 2.0 { return false; }
        let before = *car;
        let n = w.clamp(car);
        self.clamps += n as u64;
        n > 0 && (car.x != before.x || car.z != before.z || car.u != before.u || car.v != before.v)
    }
    fn wreck_step(&mut self, ws: &mut crate::ground::WreckState, brake: f64, dt: f64) -> Option<racer_glue::wreck::Writeback> {
        use racer_glue::wreck::*;
        let w = self.wall.as_ref()?;
        let gdt = if dt > 1e-4 { dt } else { 1.0 / 60.0 };
        let b = ws.body.as_mut()?;
        b.brake = racer_glue::clamp(brake, 0.0, 1.0);
        let pl = Plane::flat(0.0);
        ws.plane = pl;
        let (gx, gz) = (b.p[0], -b.p[2]);
        let r = racer_glue::hypot(gx, gz);
        let mut walls = Vec::new();
        if r > 1e-6 && w.r - r < w.carlf + w.carw + 4.0 {
            let (ux, uz) = (gx / r, gz / r);
            walls.push(WallPlane { p0: [w.r * ux, b.p[1], -(w.r * uz)], n: [-ux, 0.0, uz], soft: false });
        }
        step(b, gdt, &GroundRef::Plane(pl), &walls);
        let mut wb = writeback(b);
        let mut car = racer_glue::classicwall::CwCar::from_world(wb.x, wb.z, wb.theta, wb.theta, wb.wvx, wb.wvz);
        let (x0, z0) = (car.x, car.z);
        self.clamps += w.clamp(&mut car) as u64;
        let (dx, dz) = (car.x - x0, car.z - z0); let dl = racer_glue::hypot(dx, dz);
        if dl > 1e-4 {
            let nr = [dx / dl, 0.0, -dz / dl];
            b.p = [b.p[0] + dx, b.p[1], b.p[2] - dz];
            let vn = b.v[0] * nr[0] + b.v[1] * nr[1] + b.v[2] * nr[2];
            if vn < 0.0 { b.v = [b.v[0] - vn * nr[0], b.v[1] - vn * nr[1], b.v[2] - vn * nr[2]]; }
            wb.x = car.x; wb.z = car.z; wb.v = racer_glue::hypot(b.v[0], b.v[2]); wb.wvx = b.v[0]; wb.wvz = -b.v[2];
        }
        ws.wv = (wb.wvx, wb.wvz);
        Some(wb)
    }
    fn report(&self) -> String {
        match &self.wall {
            Some(w) => format!("skidpad: the flat pad at 0 m, tarmac everywhere, the wall at {:.0} m (FIX R-9): {} contact frames, deepest gap {:.3} m, hardest closing {:.2} m/s, {} clamps", w.r, self.contacts, self.min_gap, self.max_closing, self.clamps),
            None => "skidpad: the flat pad at 0 m, tarmac everywhere, no wall (RACER_SKIDPAD_NO_WALL)".into(),
        }
    }
    fn mismatches(&self) -> (u64, u64) { (0, 0) }
}

pub fn setup_log(refdir: &Path) -> Option<PathBuf> {
    let mut v: Vec<String> = std::fs::read_dir(refdir).ok()?.flatten()
        .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
        .filter(|n| { let l = n.to_lowercase(); l.starts_with("lotus49_skidpad") && l.ends_with(".setup.txt") })
        .collect();
    v.sort();
    v.first().map(|n| refdir.join(format!("{}.ld", &n[..n.len() - ".setup.txt".len()])))
}

fn rail() -> racer_ai::line::Line {
    let n = 160;
    let pts: Vec<(f64, f64)> = (0..n).map(|i| { let a = 2.0 * std::f64::consts::PI * i as f64 / n as f64; (RAIL_R * a.cos(), RAIL_R * a.sin()) }).collect();
    racer_ai::line::rail_from_aligned(&pts, &|_, _| 0.0)
}

pub struct PadStart {
    pub cfg: Cfg,
    pub player: SimCar,
    pub state: State,
    pub rcfg: racer_race::input::Cfg,
    pub notes: Vec<String>,
    pub x55: Option<crate::x55::X55>,
}

pub fn build(data: &Path, car: &str, opts: &crate::SessionOpts) -> Result<PadStart, String> {
    racer_glue::set_hypot_fma(false);
    let mut notes = vec![];
    let b = racer_build::session::reference_dir(&crate::session::build_data_root(data));
    let reflog = match setup_log(&b) {
        Some(p) => p,
        None => {
            notes.push(format!("no lotus49_skidpad session under {}: the default setup", b.display()));
            racer_build::session::official_ring(&b).ok_or_else(|| format!("no skidpad or official ring session under {}", b.display()))?
        }
    };
    notes.push(format!("skidpad setup <- {}", reflog.file_name().and_then(|f| f.to_str()).unwrap_or("?")));
    let pp = racer_build::session::session_params(&reflog.with_extension("setup.txt"), "default")?;
    let mut st = racer_build::session::SessionState::from_setup(&pp)?;
    let air = racer_build::session::air_density(TRACK);
    let car55 = racer_build::field::car55_key(car);
    let rad55 = car55.is_some() && opts.radial55;
    if car55.is_some() && !rad55 && st.chassis.diff.is_some_and(|d| d != racer_build::vehicle::XPLY_DIFF) {
        notes.push(format!("the 1955 cross-ply car keeps its own differential {:?} (the skidpad setup's {:?} is built for the radial cars only)", racer_build::vehicle::XPLY_DIFF, st.chassis.diff.unwrap_or_default()));
        st.chassis.diff = Some(racer_build::vehicle::XPLY_DIFF);
    }
    let me = match car55 {
        Some(k) if rad55 => racer_build::build55::build_player_rad55(&st, k, SPAWN, 0.0, air)?,
        Some(k) => racer_build::build55::build_player55(&st, k, SPAWN, 0.0, air)?,
        None => racer_build::build::build_player(&st, car, SPAWN, 0.0, air)?,
    };
    let mass = if car55.is_some() { st.mass } else { me.p[me.case.param_names.iter().position(|n| *n == "m").ok_or("no mass parameter")?] };
    let line = rail();
    let mut base = crate::start::cfg_constants();
    let pct = opts.ai_pct.map(crate::SessionOpts::clamped_pct).unwrap_or(60.0);
    let (set_grip, plan_max) = (base["RAI_SET_GRIP"].as_f64().ok_or("no RAI_SET_GRIP")?, base["RAI_PLAN_MAX"].as_f64().ok_or("no RAI_PLAN_MAX")?);
    let amax = racer_ai::pace::amax_paced(pct, set_grip, plan_max);
    use serde_json::json;
    base.insert("WETNESS".into(), json!(1.0));
    base.insert("AI_PCT".into(), json!(pct)); base.insert("AI_SEED".into(), json!(1967.0));
    base.insert("RAI_AMAX_PACED".into(), json!(amax)); base.insert("RAI_BRAKE_PACED".into(), json!(racer_ai::pace::brake_paced(amax)));
    for k in ["RAI_TALENT", "RAI_AGGR_CAR", "RAI_MINSKILL", "RAI_MRATE", "RAI_ENG"] { base.insert(k.into(), json!([])); }
    base.insert("RAI_TOTAL".into(), crate::cfgbuild::jnum(line.total));
    base.insert("AISPECS".into(), json!([]));
    let ai_line = crate::linebuild::AiLine { line, classic: Default::default(), notes: Vec::new() };
    let cfg = Cfg { m: crate::cfgbuild::derived(&ai_line, &base, &[], mass, None) };
    let total = ai_line.line.total;
    let rcfg = crate::start::race_cfg(total, 0, 3);
    let state = crate::start::initial_state(&ai_line.line, 1.0 / 60.0, 1967, &[], &[], (SPAWN.0, SPAWN.1, 0.0));
    let mut player = SimCar::from_built(me);
    player.car.rpm = (209.4 * 60.0) / (2.0 * std::f64::consts::PI);
    player.car.v = 0.0;
    let x55 = match car55 {
        Some(k) => { let kpa = racer_build::chassis::corner(&pp, "cold_pressure_kPa")?; crate::x55::X55::new(racer_build::xply::fig(k), [kpa[0] / 6.894757, kpa[1] / 6.894757, kpa[2] / 6.894757, kpa[3] / 6.894757], st.chassis.camber).map(|x| x.arm(rad55)) }
        None => None,
    };
    Ok(PadStart { cfg, player, state, rcfg, notes, x55 })
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConstDrive { pub segs: Vec<(f64, f64, f64)>, pub ramp: f64 }

impl ConstDrive {
    pub fn gate() -> ConstDrive { ConstDrive { segs: vec![(0.3, 0.6, f64::INFINITY)], ramp: 4.0 } }
    pub fn parse(s: &str, ramp: f64) -> Result<ConstDrive, String> {
        let mut segs = Vec::new();
        for part in s.split(';').map(str::trim).filter(|p| !p.is_empty()) {
            let f: Vec<f64> = part.split(',').map(|x| x.trim().parse::<f64>().map_err(|_| format!("JM_SKIDPAD_DRIVE: \"{part}\" is not \"<steer>,<throttle>[,<secs>]\""))).collect::<Result<_, _>>()?;
            if f.len() < 2 { return Err(format!("JM_SKIDPAD_DRIVE segment needs \"<steer>,<throttle>[,<secs>]\", got \"{part}\"")); }
            segs.push((f[0].clamp(-1.0, 1.0), f[1].clamp(0.0, 1.0), f.get(2).copied().unwrap_or(f64::INFINITY)));
        }
        if segs.is_empty() { return Err("JM_SKIDPAD_DRIVE is empty".into()); }
        Ok(ConstDrive { segs, ramp: ramp.max(1e-3) })
    }
    pub fn from_env() -> ConstDrive {
        let ramp = std::env::var("JM_SKIDPAD_RAMP").ok().and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(4.0);
        match std::env::var("JM_SKIDPAD_DRIVE") {
            Ok(s) if !s.trim().is_empty() => ConstDrive::parse(&s, ramp).unwrap_or_else(|e| { eprintln!("racer: {e}: the skidpad driver holds 0.3,0.6"); ConstDrive { ramp: ramp.max(1e-3), ..ConstDrive::gate() } }),
            _ => ConstDrive { ramp: ramp.max(1e-3), ..ConstDrive::gate() },
        }
    }
    pub fn input(&self, t: f64) -> Input {
        let (mut i, mut t0) = (0usize, 0.0);
        while i + 1 < self.segs.len() && t >= t0 + self.segs[i].2 { t0 += self.segs[i].2; i += 1; }
        let prev = if i == 0 { 0.0 } else { self.segs[i - 1].0 };
        let k = ((t - t0) / self.ramp).clamp(0.0, 1.0);
        Input { throttle: self.segs[i].1, brake: 0.0, steer: prev + (self.segs[i].0 - prev) * k, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_constant_driver_ramps_then_holds_and_steps_through_its_segments() {
        let d = ConstDrive::parse("0.3,0.6", 4.0).unwrap();
        assert_eq!(d.input(0.0).steer, 0.0);
        assert!((d.input(2.0).steer - 0.15).abs() < 1e-12);
        assert_eq!(d.input(10.0).steer, 0.3);
        assert_eq!(d.input(10.0).throttle, 0.6);
        assert!(d.input(10.0).autoshift && d.input(10.0).brake == 0.0);
        let m = ConstDrive::parse("0.2,0.5,10; -0.2,0.7", 4.0).unwrap();
        assert_eq!(m.input(9.9).steer, 0.2);
        assert!((m.input(12.0).steer - 0.0).abs() < 1e-12, "half way from 0.2 to -0.2");
        assert_eq!(m.input(20.0).throttle, 0.7);
        assert!(ConstDrive::parse("0.3", 4.0).is_err());
        assert_eq!(ConstDrive::gate(), ConstDrive::parse("0.3,0.6", 4.0).unwrap());
    }
    #[test]
    fn the_pad_is_flat_tarmac_and_without_the_wall_has_no_walls() {
        let mut g = PadGround::with_wall(false);
        assert_eq!(g.z(123.0, -45.0), 0.0);
        assert_eq!(g.wheel_mus(1.0, 2.0, 0.3), Some([1.0; 4]));
        assert_eq!(g.on_road(500.0, 500.0, 0.0), Some(true));
        assert!(g.player_contact(0.0, 0.0, 0.0, 1.0 / 60.0, (0.0, 0.0)).is_none() && g.fence(0.0, 0.0, 10.0, 0.0, 1.0 / 60.0, (0.0, 0.0), false, 0.0).is_none());
    }
    #[test]
    fn the_wall_pushes_a_car_that_reaches_it_back_to_the_centre() {
        let mut g = PadGround::with_wall(true);
        let w = g.wall.clone().unwrap();
        assert!(w.r > 100.3 + 20.0, "room for a spin outside the 200 m circle");
        assert!((w.gap(100.0, 0.0, 0.0).0 - (WALL_R - 100.0 - w.carlf - w.carw)).abs() < 1e-12);
        assert!((w.gap(0.0, 100.0, 0.0).0 - (WALL_R - (100.0f64.hypot(w.carlf)) - w.carw)).abs() < 1e-9);
        assert_eq!(g.player_contact(50.0, 0.0, 0.0, 1.0 / 60.0, (30.0, 0.0)), Some([0.0; 6]));
        let x = WALL_R - w.carlf - w.carw + 0.1;
        let f = g.player_contact(x, 0.0, 0.0, 1.0 / 60.0, (30.0, 0.0)).unwrap();
        assert!(f[0] < -1.0e3 && f[3] > 1.0e3 && (f[5] - 30.0).abs() < 1e-9, "{f:?}");
        assert_eq!(g.contacts, 1);
        let mut car = racer_glue::classicwall::CwCar::from_world(WALL_R - w.carlf - w.carw + 1.0, 0.0, 0.0, 0.0, 20.0, 5.0);
        assert!(g.player_clamp(&mut car));
        assert!((w.gap(car.x, car.z, car.th).0 + w.pen).abs() < 1e-9, "{}", w.gap(car.x, car.z, car.th).0);
        let (wx, wz) = car.world_velocity();
        assert!(wx.abs() < 1e-9 && (wz - 5.0).abs() < 1e-9, "the speed along the wall is kept: {wx} {wz}");
    }
    #[test]
    fn the_wall_switch_removes_the_wall_only_when_set() {
        assert!(wall_on_with(None) && wall_on_with(Some("")) && wall_on_with(Some("0")));
        assert!(!wall_on_with(Some("1")) && !wall_on_with(Some("yes")));
    }
    #[test]
    fn the_skidpad_setup_is_the_first_skidpad_session_by_name() {
        let t = std::env::temp_dir().join(format!("racer_skidpad_ref_{}", std::process::id()));
        std::fs::create_dir_all(&t).unwrap();
        for n in ["lotus49_skidpad 2026-06-24 16-06-44.setup.txt", "lotus49_skidpad 2026-06-24 15-46-39.setup.txt", "lotus49_nurburgring x.setup.txt"] { std::fs::write(t.join(n), "").unwrap(); }
        assert_eq!(setup_log(&t).unwrap(), t.join("lotus49_skidpad 2026-06-24 15-46-39.ld"));
        std::fs::remove_dir_all(&t).ok();
    }
}
