// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cars::{self, SimCar};
use crate::ground::Ground;
use crate::proj::project;
use racer_ai::racecraft::{self, Stepped};
use racer_ai::{book, cfg::Cfg, clamp, cos, dec, hypot, sin};
use racer_race::{input::{Ev, Reader}, Compat, Race};
use crate::opts::SessionOpts;
use crate::prestep::PreStep;
use racer_sim::trace::Frame;
use racer_sim::world::{AiCar, Car as WCar, Input, Pose, World};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const DRAFT_LAT: f64 = 2.8;
const TOW_MAX: f64 = 4.0;
const RAI_DRAFT_LEN: f64 = 40.0;
const DRAFT_LEN: f64 = 26.0;
const DRAFT_DRAG_CUT: f64 = 0.45;
const GRASS_DRAG: f64 = 0.30;
const GRASS_SLIP: f64 = 0.15;

pub struct TraceFeed { pub frames: Arc<Vec<Frame>> }

pub struct SessionConfig {
    pub cfg_json: PathBuf,
    pub cars_json: PathBuf,
    pub track: String,
    pub ground: Box<dyn Ground>,
    pub feed: Option<TraceFeed>,
    pub dt: f64,
    pub free: bool,
    pub args_from_trace: bool,
    pub walls_from_trace: bool,
    pub glue_solids: bool,
    pub build: Option<BuildSource>,
    pub sw: Switches,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Switches {
    pub tyre_temp: bool,
    pub classic_walls: bool,
    pub wreck: bool,
}
impl Switches {
    pub fn all() -> Switches { Switches { tyre_temp: true, classic_walls: true, wreck: true } }
    pub fn from_env() -> Switches {
        let e = |k: &str| std::env::var(k).is_ok(); let all = e("RACER_SESSION_GLUE_ALL");
        Switches { tyre_temp: all || e("RACER_SESSION_TT"), classic_walls: all || e("RACER_SESSION_CW"), wreck: all || e("RACER_SESSION_WRECK") }
    }
    pub fn free() -> Switches { if std::env::var("RACER_SESSION_GLUE_OFF").is_ok() { Switches::from_env() } else { Switches::all() } }
    pub fn any(&self) -> bool { self.tyre_temp || self.classic_walls || self.wreck }
}

pub struct BuildSource {
    pub data_root: PathBuf,
    pub tab: Option<PathBuf>,
    pub laplen: Option<f64>,
    pub player: String,
}

#[derive(Clone, Debug, Default)]
pub struct BuildReport {
    pub used: bool,
    pub note: String,
    pub diffs: Vec<(usize, usize, usize)>,
    pub setup: Option<racer_data::setup_text::Params>,
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub frames: usize,
    pub player_args_differ: u64,
    pub player_args_first: Option<(usize, [f64; 4], [f64; 4])>,
    pub injected_retire: u64, pub injected_limp: u64,
    pub oos_cars: u64,
    pub player_contacts: u64,
    pub remote_ai_contacts: u64,
    pub wall_adopted: Vec<u64>, pub wall_first: Vec<Option<usize>>,
    pub ground_mismatch: (u64, u64),
    pub pre_cmp: [(u64, u64); 8], pub pre_first: Option<(usize, usize)>,
    pub tt_cmp: (u64, u64), pub tt_first: Option<usize>,
    pub build: BuildReport,
}

struct AiRt { prev_upset: Vec<bool>, prev_abs: Vec<f64> }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdCfg { pub v: f64, pub prof_pace: f64, pub traffic: bool,
    pub recover_s: f64,
    pub plan_profile: bool, pub amax: f64 }
impl Default for AdCfg { fn default() -> Self { AdCfg { v: 45.0, prof_pace: 0.0, traffic: false, recover_s: 0.0, plan_profile: false, amax: 8.0 } } }
impl AdCfg {
    pub fn from_env() -> AdCfg {
        let f = |k: &str, d: f64| std::env::var(k).ok().and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(d);
        AdCfg { v: f("RACER_AD_V", 45.0), prof_pace: f("RACER_AD_PACE", 0.0), traffic: std::env::var("RACER_AD_TRAFFIC").map_or(false, |s| s != "0"), recover_s: f("RACER_AD_RECOVER", 0.0),
            plan_profile: std::env::var("RACER_AD_PROFILE").map_or(false, |s| s == "plan"), amax: f("RACER_AD_AMAX", 8.0) }
    }
}

pub fn curvature_profile(l: &racer_ai::line::Line, amax: f64, vmax: f64, vmin: f64) -> (f64, Vec<f64>) {
    let ds = 5.0; let n = ((l.total / ds).round() as usize).max(2);
    let mut v: Vec<f64> = (0..n).map(|i| { let s = i as f64 * ds; let k = l.curv_at(s).max(l.curv_at(s + 0.5 * ds)).max(1e-4); (amax / k).sqrt().clamp(vmin, vmax) }).collect();
    for _ in 0..2 { for i in (0..n).rev() { let j = (i + 1) % n; let lim = (v[j] * v[j] + 2.0 * amax * ds).sqrt(); if v[i] > lim { v[i] = lim; } } }
    (ds, v)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FfbSnap { pub obs: racer_phys::drive::FfbObs, pub jolt: f64 }

pub struct Session {
    cfg: SessionConfig,
    pub world: World,
    pub frame: usize,
    pub player: SimCar,
    pub ai: Vec<SimCar>,
    pub race: Race,
    rd: Reader,
    pub rc: racecraft::Rc,
    pub ad_line: Option<racer_ai::line::Line>,
    pub ad_fork: Option<racer_ai::line::Line>,
    pub ad_fork_spans: Vec<(f64, f64)>,
    pub want_ffb: bool,
    pub ffb_snap: Option<FfbSnap>,
    pub ffb_jolt: f64,
    pub ad_prof: std::sync::OnceLock<(f64, Vec<f64>)>,
    pub ad_slow: f64,
    pub ad_recoveries: u32,
    pub aid: crate::aidrive::AiDrive,
    pub ad_cfg: AdCfg,
    pub cline: racer_ai::line::Line,
    st: Option<racecraft::State>,
    mt: racer_ai::rng::Mt,
    ix: Option<Arc<dec::Index>>, ix_names: Option<Arc<Vec<String>>>,
    rt: AiRt,
    pub stats: Stats,
    prev_ai: (Vec<i64>, Vec<f64>),
    onroad_end: Vec<bool>,
    syms: Vec<String>,
    pub pre: PreStep,
    ai_off: Vec<bool>,
    ev_pending: Vec<Ev>,
    mass_ix: Option<usize>,
    rst_pending: bool,
    pub x55: Option<crate::x55::X55>,
    pub map_line: Option<racer_sim::world::MapLine>,
    pub ai_x55: Vec<Option<crate::x55::X55>>,
    pub tt: racer_glue::tyre_temp::TyreTemp,
    cam_ix: Option<[usize; 4]>,
    pub wreck: crate::ground::WreckState,
    bnd: [f64; 4],
    pub net: Option<crate::netrace::NetRace>,
    pub opts: SessionOpts,
    pub field_lap: f64,
    pub grid_formed: bool,
    qual_ai_extra: Vec<f64>,
    pub rst_last: bool,
    engk: f64,
    pub end_practice: bool,
    spawn: (f64, f64),
    slide: Vec<crate::skid::CarSlide>, ai_steer: Vec<f64>,
    patch_f: crate::tyre::PatchFilter,
    start_state: Option<racecraft::State>,
    from_data: bool,
    specs: Vec<serde_json::Value>,
    pub pitx: crate::pitrun::PitX,
    pub ledger: racer_glue::ledger::Ledger,
    pub fuel: Option<crate::fuel::Fuel>,
    burn_ix: Option<usize>,
    pub eng: Option<racer_phys::enginetemp::EngineTemp>,
    stall_hold: Option<(f64, f64, f64)>,
    pub pad: Option<crate::skidpad::ConstDrive>,
    pub start_lights: Option<StartLights>,
}

#[derive(Clone, Debug, Default)]
pub struct StartLights { pub need_arm: bool, pub armed: bool, pub held_t: f64, pub prompt_t: f64, pub green_at: Option<f64>,
    pub arm_press: bool }
pub const START_COUNTDOWN: f64 = 5.0;
pub const START_GO_SHOW: f64 = 1.5;

fn limp_elig(rc: &racecraft::Rc, st: &racecraft::State, i: usize) -> bool {
    let (k, f) = (&rc.pk, &st.flags[i - 1]);
    k.repair_on && k.is_race && f.out_t.is_nan() && !f.gone && f.rep.0 == 0 && f.cool_st.0 == 0 && rc.pitt && k.pit_in.is_finite()
}
const ABS_ONSET: f64 = 5.0;
const HIT_OUT: f64 = 20.0;
fn ledger_cfg(rc: &racecraft::Rc) -> racer_glue::ledger::Cfg { racer_glue::ledger::Cfg { abs_on: true, onset: ABS_ONSET, limp_ms: rc.pk.limp_ms, hit_out_ms: HIT_OUT } }

fn player_param(names: &[String], n: &str) -> Option<usize> { names.iter().position(|x| x == n) }

fn same(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }

fn wcar(c: &SimCar, base: &WCar) -> WCar {
    let k = &c.car;
    WCar { gear: k.gear, zref: k.zref, zr_prev: k.zr_prev, x: k.x, y: k.y, z: k.z, theta: k.theta, v: k.v, t: k.t, rpm: k.rpm, gear_n: k.gear_n,
           lapdist: base.lapdist, laps: base.laps, lateral: base.lateral, along: base.along, ontrack: base.ontrack,
           pitch: k.pitch, roll: k.roll, vacc: k.vacc, heave: k.heave, rh: k.rh, grounded: k.grounded, toff: k.toff,
           vref: k.vref, vref_set: k.vref_set, gsl: k.gsl, gsl_set: k.gsl_set, gslt: base.gslt }
}

impl Session {
    pub fn new(cfg: SessionConfig, data_root: &Path) -> Result<Session, String> { Session::new_with(cfg, data_root, SessionOpts::default()) }

    pub fn new_with(cfg: SessionConfig, _data_root: &Path, opts: SessionOpts) -> Result<Session, String> {
        let mut all = cars::load(&cfg.cars_json)?;
        let all_names: Vec<String> = all[0].case.param_names.iter().map(|s| s.to_string()).collect();
        let ai: Vec<SimCar> = all.split_off(1);
        let player = all.pop().ok_or("no player car")?;
        let dir = cfg.cfg_json.parent().unwrap_or(Path::new("."));
        let stem = cfg.cfg_json.file_name().and_then(|s| s.to_str()).and_then(|s| s.strip_suffix(".cfg.json")).ok_or("cfg file name")?.to_string();
        let mut c = Cfg::load_merged(dir, &stem)?;
        let mut opts = opts;
        if c.has("WETNESS") { opts.wet = (c.f("WETNESS") as u8).clamp(1, 7); }
        let field_lap = opts.apply_to_cfg(&mut c)?;
        let mut rc = racecraft::Rc::new(&c);
        let mut rd = Reader::default();
        let feed = cfg.feed.as_ref().ok_or("a session without a trace feed is not wired yet (racer_session_run starts from frame 0 of a trace)")?;
        let f0 = &feed.frames[0];
        let k0 = feed.frames.iter().position(|f| f.get("you.x").map_or(false, |x| x.to_bits() == player.car.x.to_bits() && f.get("you.t").map_or(false, |t| t.to_bits() == player.car.t.to_bits())))
            .ok_or("no traced frame has the car build's position and clock")?;
        let mut rcfg = rd.cfg(f0)?;
        opts.apply_to_race(&mut rcfg);
        let nai = rcfg.nai;
        rc.pk.race_laps = rcfg.laps_r;
        if let Some(pc) = rd.pit_cfg(f0, nai) { rc.pk.prac_laps = pc.practice_laps; rc.pk.prac_pause = pc.pause; } else { rc.pk.prac_laps = (3.0, 7.0); rc.pk.prac_pause = (60.0, 240.0); }
        let _rail = rc.own_rail(&c);
        let cline = rc.line.clone();
        let mut player = player; let mut ai = ai;
        let build_report = match &cfg.build {
            None => BuildReport { note: "no build source: the pack's car builds".into(), ..Default::default() },
            Some(b) => match build_from_data(b, &cfg, &c, rcfg.laps_r, &mut player, &mut ai) {
                Ok(r) => r,
                Err(e) => BuildReport { used: false, note: format!("the car build from the game data failed ({e}): the pack's car builds stand"), diffs: Vec::new(), setup: None },
            },
        };
        let mut race = Race::new(rcfg, &cfg.track, opts.compat.unwrap_or_else(Compat::julia));
        if let Some(pc) = rd.pit_cfg(f0, nai) { race.enable_pits(pc); }
        let mut fin0 = rd.frame_in(f0, nai)?;
        race.step(&fin0);
        for k in 1..=k0 { fin0 = rd.frame_in(&feed.frames[k], nai)?; race.step(&fin0); }
        let mut mt = racer_ai::rng::Mt::from_seed(c.i("AI_SEED"));
        let _ = &mut mt;
        let world = World::from_frame(&feed.frames[k0])?;
        let tt0 = { let f = &feed.frames[k0]; let v: Vec<f64> = (1..=24).map(|j| f.get(&format!("tt0_{j}")).unwrap_or(f64::NAN)).collect();
            if v.iter().all(|x| x.is_finite()) { Some(v) } else { None } };
        let syms = f0.syms.to_vec();
        let n = nai;
        let mut sess = Session { world, frame: k0 + 1, player, ai, race, rd, rc, ad_line: None, ad_fork: None, ad_fork_spans: Vec::new(), ad_cfg: AdCfg::from_env(), ad_slow: 0.0, ad_prof: Default::default(), ad_recoveries: 0, aid: crate::aidrive::AiDrive::new(Some(&c)), want_ffb: false, ffb_snap: None, ffb_jolt: 0.0, cline, st: None, mt, ix: None, ix_names: None,
                     rt: AiRt { prev_upset: vec![false; n], prev_abs: vec![0.0; n] }, stats: Stats { build: build_report, ..Default::default() },
                     prev_ai: (fin0.ai_lap.clone(), fin0.ai_s.clone()), onroad_end: vec![true; n], syms,
                     pre: { let mut p = PreStep::default(); p.wet = opts.wet; p }, ai_off: vec![false; n], ev_pending: Vec::new(),
                     mass_ix: player_param(&all_names, "m"), rst_pending: false,
                     tt: { let mut t = racer_glue::tyre_temp::TyreTemp::new(Default::default()); if let Some(v) = &tt0 { for z in 0..3 { for w in 0..4 { t.surf[w][z] = v[w + 4 * z]; t.carc[w][z] = v[12 + w + 4 * z]; } } } t },
                     cam_ix: { let q: Vec<Option<usize>> = ["camFL", "camFR", "camRL", "camRR"].iter().map(|n| player_param(&all_names, n)).collect(); if q.iter().all(|x| x.is_some()) { Some([q[0].unwrap(), q[1].unwrap(), q[2].unwrap(), q[3].unwrap()]) } else { None } },
                     wreck: Default::default(), x55: None, map_line: None, ai_x55: Vec::new(), bnd: [0.0; 4], net: None, opts: opts.clone(), field_lap, grid_formed: false, qual_ai_extra: Vec::new(), rst_last: false, engk: c.m.get("RAI_ENGK").and_then(|v| v.as_f64()).unwrap_or(1.0), end_practice: false, spawn: (0.0, 0.0), slide: Vec::new(), ai_steer: Vec::new(), patch_f: Default::default(), start_state: None, from_data: false, specs: Vec::new(), pitx: Default::default(), ledger: Default::default(), fuel: None, burn_ix: None, eng: None, stall_hold: None, pad: None, start_lights: None,
                     cfg };
        sess.spawn = (sess.player.car.x, sess.player.car.z);
        sess.slide = vec![Default::default(); n + 1]; sess.ai_steer = vec![0.0; n];
        sess.prepare_autodrive(_data_root);
        Ok(sess)
    }

    pub fn from_data(data: &Path, tracks: &Path, track: &str, glue: Option<&Path>, car: &str, nai: usize, opts: SessionOpts) -> Result<Session, String> {
        if crate::skidpad::is_skidpad(track) { return Session::skidpad(data, tracks, car, opts); }
        let mut opts = opts; opts.wet = opts.wet.clamp(1, 7);
        let ds = crate::startdata::build(data, tracks, track, glue, car, nai, &opts)?;
        let ds_laplen = ds.laplen;
        let mut c = ds.cfg;
        let field_lap = opts.apply_to_cfg(&mut c)?;
        let mut rc = racecraft::Rc::new(&c);
        let mut rcfg = ds.rcfg;
        opts.apply_to_race(&mut rcfg);
        rc.pk.race_laps = rcfg.laps_r; rc.pk.is_race = rcfg.is_race;
        if let Some(v) = std::env::var("RACER_LIMP_MS").ok().and_then(|v| v.parse::<f64>().ok()) { rc.pk.limp_ms = v; }
        rc.pk.prac_laps = crate::pitrun::practice_range("JM_PRACTICE_LAPS", (3.0, 7.0)); rc.pk.prac_pause = crate::pitrun::practice_range("JM_PRACTICE_PAUSE", (60.0, 240.0));
        let (player, mut ai) = (ds.player, ds.ai);
        let mut state = ds.state;
        let mut pit_notes: Vec<String> = Vec::new();
        let pitcfg = rc.pit.as_ref().map(|pf| crate::pitrun::pit_cfg(&c, &rcfg, pf, nai));
        if opts.practice { if let Some(pf) = rc.pit.as_ref() {
            let hat = |x: f64, z: f64| { let r = ds.ground.tables().terrain.hat3d(x, z, f64::INFINITY); if r.2 { Some(r.0) } else { None } };
            let n = crate::pitrun::stall_start(pf, &mut state, &mut ai, &rc.line, &hat, &mut pit_notes);
            pit_notes.push(format!("practice: {n} AI parked in their stalls"));
        } }
        let mut race = Race::new(rcfg, track, opts.compat.unwrap_or_else(Compat::julia));
        if let Some(pc) = pitcfg { race.enable_pits(pc); }
        let own = crate::pitbox::own_rule_on() && rc.pit.as_ref().is_some_and(|pf| pf.stall_on && !pf.stalls.is_empty());
        if own { if let Some(p) = race.pits.as_mut() { p.own = Some(racer_race::pit::OwnStall { repairs: opts.pit_repairs, ..Default::default() }); } }
        let mut sess = Session::assemble(track, &c, rc, race, player, ai, state, (ds.spawn.0, ds.spawn.1), Box::new(ds.ground), ds.x55, ds.ai_x55, pit_notes, field_lap, opts);
        sess.pitx.car = crate::pitbox::car_size(sess.x55.is_some());
        sess.refresh_stall();
        match sess.pitx.stall.as_ref() {
            Some(st) => { let l = format!("your pit stall: stall_{} (Classic {:.1} m, lateral {:.2}), {:.2} m x {:.2} m", st.k, st.sd, st.sl, st.len, st.wid); sess.pitx.lines.push(l); }
            None if own => sess.pitx.lines.push("your pit stall: none (no room in the pit lane) -- a stop in the pit box stretch repairs".into()),
            None => {}
        }
        sess.enable_fuel(ds_laplen, track);
        sess.enable_engine_temp(car);
        sess.prepare_autodrive(tracks);
        sess.stall_start();
        Ok(sess)
    }

    fn skidpad(data: &Path, tracks: &Path, car: &str, opts: SessionOpts) -> Result<Session, String> {
        let mut opts = opts;
        opts.wet = 1; opts.practice = true; opts.qual = false;
        let ps = crate::skidpad::build(data, car, &opts)?;
        for n in &ps.notes { eprintln!("racer: {n}"); }
        let mut c = ps.cfg;
        let field_lap = opts.apply_to_cfg(&mut c)?;
        let mut rc = racecraft::Rc::new(&c);
        let mut rcfg = ps.rcfg;
        opts.apply_to_race(&mut rcfg);
        rc.pk.race_laps = rcfg.laps_r; rc.pk.is_race = rcfg.is_race;
        let mut race = Race::new(rcfg, crate::skidpad::TRACK, opts.compat.unwrap_or_else(Compat::julia));
        if crate::skidpad::wall_on() { race.enable_pits(crate::skidpad::pit_cfg()); }
        let sp = crate::skidpad::SPAWN;
        let mut sess = Session::assemble(crate::skidpad::TRACK, &c, rc, race, ps.player, Vec::new(), ps.state, (sp.0, sp.1), Box::new(crate::skidpad::PadGround::new()), ps.x55, Vec::new(), ps.notes, field_lap, opts);
        sess.pad = Some(crate::skidpad::ConstDrive::from_env());
        sess.enable_engine_temp(car);
        sess.prepare_autodrive(tracks);
        Ok(sess)
    }

    #[allow(clippy::too_many_arguments)]
    fn assemble(track: &str, c: &Cfg, rc: racecraft::Rc, race: Race, player: SimCar, ai: Vec<SimCar>, state: racecraft::State, spawn: (f64, f64), ground: Box<dyn Ground>,
                x55: Option<crate::x55::X55>, ai_x55: Vec<Option<crate::x55::X55>>, pit_notes: Vec<String>, field_lap: f64, opts: SessionOpts) -> Session {
        let n = ai.len();
        let cline = rc.line.clone();
        let all_names: Vec<String> = player.case.param_names.iter().map(|s| s.to_string()).collect();
        let mt = state.rng2.clone();
        let (px, pz) = spawn;
        let mut w = World::empty(n);
        w.session.phase = "race".into();
        let cfg = SessionConfig { cfg_json: PathBuf::new(), cars_json: PathBuf::new(), track: track.to_string(), ground, feed: Some(TraceFeed { frames: Arc::new(Vec::new()) }),
            dt: 0.016666666666666666, free: true, args_from_trace: false, walls_from_trace: false, glue_solids: true, build: None, sw: Switches::free() };
        let specs: Vec<serde_json::Value> = c.m.get("AISPECS").and_then(|v| v.as_array().cloned()).unwrap_or_default();
        let mut sess = Session { world: w, frame: 0, player, ai, race, rd: Reader::default(), rc, ad_line: None, ad_fork: None, ad_fork_spans: Vec::new(), ad_cfg: AdCfg::from_env(), ad_slow: 0.0, ad_prof: Default::default(), ad_recoveries: 0, aid: crate::aidrive::AiDrive::new(Some(c)),
            want_ffb: false, ffb_snap: None, ffb_jolt: 0.0, cline, st: None, mt, ix: None, ix_names: None, rt: AiRt { prev_upset: vec![false; n], prev_abs: vec![0.0; n] },
            stats: Stats { build: BuildReport { used: true, note: "built from the game data".into(), ..Default::default() }, ..Default::default() },
            prev_ai: (vec![0; n], vec![0.0; n]), onroad_end: vec![true; n], syms: vec!["race".into(), "practice".into()], pre: { let mut p = PreStep::default(); p.wet = opts.wet; p }, ai_off: vec![false; n], ev_pending: Vec::new(),
            mass_ix: player_param(&all_names, "m"), rst_pending: false, tt: racer_glue::tyre_temp::TyreTemp::new(Default::default()),
            cam_ix: { let q: Vec<Option<usize>> = ["camFL", "camFR", "camRL", "camRR"].iter().map(|n| player_param(&all_names, n)).collect(); if q.iter().all(|x| x.is_some()) { Some([q[0].unwrap(), q[1].unwrap(), q[2].unwrap(), q[3].unwrap()]) } else { None } },
            wreck: Default::default(), bnd: [0.0; 4], net: None, opts: opts.clone(), field_lap, grid_formed: false, qual_ai_extra: Vec::new(), rst_last: false,
            engk: c.m.get("RAI_ENGK").and_then(|v| v.as_f64()).unwrap_or(1.0), end_practice: false, spawn: (px, pz), slide: vec![Default::default(); n + 1], ai_steer: vec![0.0; n], patch_f: Default::default(),
            start_state: Some(state), x55, map_line: None, ai_x55, from_data: true, specs, pitx: { let mut x = crate::pitrun::PitX::from_env(); x.lines = pit_notes; x }, ledger: Default::default(), fuel: None, burn_ix: None, eng: None, stall_hold: None, pad: None, start_lights: None, cfg };
        for i in 0..4 { let mc = (0..3).map(|z| sess.tt.carc[i][z] / 3.0).sum::<f64>(); sess.tt.mu[i] = crate::tyre::grip_for(&sess.tt, mc, sess.opts.wet as i32); }
        sess
    }

    pub fn build_report(&self) -> &BuildReport { &self.stats.build }

    pub fn free_from_pack(data: &Path, tracks: &Path, pack_dir: &Path, track: &str) -> Result<(Session, Arc<Vec<Frame>>), String> {
        Session::free_from_pack_car(data, tracks, pack_dir, track, "Lotus")
    }
    pub fn free_from_pack_car(data: &Path, tracks: &Path, pack_dir: &Path, track: &str, car: &str) -> Result<(Session, Arc<Vec<Frame>>), String> {
        Session::free_from_pack_opts(data, tracks, pack_dir, track, car, SessionOpts::default())
    }
    pub fn free_from_pack_opts(_data: &Path, tracks: &Path, pack_dir: &Path, track: &str, car: &str, opts: SessionOpts) -> Result<(Session, Arc<Vec<Frame>>), String> {
        if opts.wet > 1 { return Err("a wet track is built from the game data: a start pack holds the dry plan (leave --pack out)".into()); }
        let pack = crate::startpack::open(pack_dir, track)?;
        let frames = Arc::new(racer_sim::trace::read(&pack.trace)?);
        let ground = match (&pack.glue, &pack.tab) {
            (Some(g), _) => crate::glue_ground::GlueGround::from_glue(tracks, track, g)?,
            (None, Some(tab)) => crate::glue_ground::GlueGround::load_with(tracks, track, tab, None, false, true)?,
            _ => return Err(format!("start pack for {track}: neither {track}.glue nor {track}.ground.tab")) };
        let laplen = ground.lap_length();
        let cfg = SessionConfig { cfg_json: pack.cfg_json, cars_json: pack.cars_json, track: track.to_string(), ground: Box::new(ground), feed: Some(TraceFeed { frames: frames.clone() }),
            dt: 0.016666666666666666, free: true, args_from_trace: false, walls_from_trace: false, glue_solids: true,
            build: Some(BuildSource { data_root: build_data_root(_data), tab: if pack.glue.is_some() { None } else { pack.tab.clone() }, laplen, player: racer_build::field::player_chassis(car).into() }), sw: Switches::free() };
        let mut s = Session::new_with(cfg, tracks, opts)?;
        if let Some(l) = laplen { s.enable_fuel(l, track); }
        s.enable_engine_temp(car);
        Ok((s, frames))
    }

    fn stall_start(&mut self) {
        if !self.opts.practice || self.opts.no_stall_start { return; }
        if let Some(d) = std::env::var("RACER_PARK_BEFORE_STALL").ok().and_then(|v| v.trim().parse::<f64>().ok()) { if self.park_before_stall(d) { return; } }
        let k = self.rc.pit.as_ref().map_or(0, |pf| crate::pitbox::human_stall_k(pf, self.ai.len(), self.my_car_id()));
        self.stall_start_at(k);
    }

    pub fn park_before_stall(&mut self, d: f64) -> bool {
        let (Some(pf), Some(st)) = (self.rc.pit.as_ref(), self.pitx.stall.clone()) else { return false };
        let sg = racer_ai::jmod(st.sd - d, pf.tlap);
        let r = racer_ai::clamp(1.0 - (d - 5.0) / 30.0, 0.0, 1.0);
        let lat = if pf.has_pit_line() { pf.pit_dlat(sg) * (1.0 - r) + st.sl * r } else { st.sl };
        let (w, a, b) = (pf.tworld(sg, lat), pf.tworld(sg - 1.0, lat), pf.tworld(sg + 1.0, lat));
        self.park(w.0, w.1, racer_ai::atan2(b.1 - a.1, b.0 - a.0));
        self.pitx.lines.push(format!("practice: you start {d:.0} m before your stall (stall_{})", st.k));
        true
    }

    pub fn my_car_id(&self) -> u8 { self.net.as_ref().map_or(1, |n| n.my_id()) }

    pub fn refresh_stall(&mut self) {
        let (nai, id, car) = (self.ai.len(), self.my_car_id(), self.pitx.car);
        self.pitx.stall = if self.race.pits.as_ref().is_some_and(|p| p.own.is_some()) { self.rc.pit.as_ref().and_then(|pf| crate::pitbox::human_stall(pf, nai, id, car)) } else { None };
    }

    pub fn stall_start_at(&mut self, k: i64) -> bool {
        let Some(pf) = self.rc.pit.as_ref() else { return false };
        let Some((sd, sl)) = crate::pitbox::stall_at(pf, k) else { return false };
        let w = pf.tworld(sd, sl);
        let (s, lat) = project(&self.cline, w.0, w.1, None);
        let (px, _py, pz, th) = self.cline.pose_at(s, lat);
        self.park(px, pz, th);
        let l = format!("practice: you start in your stall (stall_{}) -- centreline s {:.1} lat {:.1}; world ({:.2}, {:.2}) for the stall's ({:.2}, {:.2})", k, s, lat, px, pz, w.0, w.1);
        self.pitx.lines.push(l);
        true
    }

    pub fn park(&mut self, px: f64, pz: f64, th: f64) {
        self.player.car.place(px, pz, th, 0.0);
        self.cfg.ground.resync_player(self.player.car.zref);
        let h = self.cfg.ground.z(px, pz);
        self.player.car.settle(Some(h));
        self.cfg.ground.resync_player(self.player.car.zref);
        self.cfg.ground.classicw_teleported();
        self.race.s_prev = project(&self.rc.line, px, pz, None).0;
        self.stall_hold = Some((px, pz, th));
    }

    pub fn enable_engine_temp(&mut self, car: &str) {
        if std::env::var("RACER_ENGINE_TEMP").is_ok_and(|v| v == "0") { self.eng = None; return; }
        let cold = self.opts.practice;
        self.eng = Some(racer_phys::enginetemp::EngineTemp::new(racer_build::carphys::engine_spec(car), self.tt.cfg.air, cold));
    }

    pub fn enable_fuel(&mut self, laplen: f64, track: &str) {
        if std::env::var("RACER_FUEL").is_ok_and(|v| v == "0") { return; }
        self.burn_ix = self.player.case.param_names.iter().position(|n| *n == "tank₊m_burn");
        if self.burn_ix.is_some() {
            self.fuel = Some(crate::fuel::Fuel::new(racer_build::session::fuel_start_litres(3.0, laplen), racer_build::session::air_density(crate::startdata::tracksel(track))));
        }
    }

    pub fn form_grid(&mut self, qtime: f64) -> i64 {
        const ROW: f64 = 9.0; const GRID_LANE: f64 = 2.2;
        self.grid_formed = true;
        if let Some(e) = self.eng.as_mut() { e.st = racer_phys::enginetemp::ThermalState::warm(&e.spec); }
        let nai = self.ai.len();
        if nai == 0 || self.st.is_none() { return 1; }
        let total = self.rc.line.total;
        let base = if self.field_lap.is_finite() { self.field_lap } else { total / 40.0 };
        let mut entr: Vec<(i64, f64)> = vec![(0, qtime)];
        for i in 0..nai { entr.push((i as i64 + 1, base * (1.0 + 0.004 * i as f64))); }
        entr.sort_by(|a, b| a.1.total_cmp(&b.1));
        let prank = entr.iter().position(|e| e.0 == 0).unwrap() as i64 + 1;
        let sp = project(&self.rc.line, self.spawn.0, self.spawn.1, None).0;
        let line = self.rc.line.clone();
        for (pos, (id, _)) in entr.iter().enumerate() {
            if *id == 0 { continue; }
            let i = *id as usize - 1; let r = pos as i64 + 1;
            let s_new = racer_ai::jmod(sp - (r - prank) as f64 * ROW, total);
            let lane = if r % 2 == 1 { GRID_LANE } else { -GRID_LANE };
            let lap = if r > prank { -1 } else { 0 };
            let (x, _y, z, th) = line.pose_at(s_new, lane);
            self.cfg.ground.begin(self.frame, i + 1);
            let h = self.cfg.ground.z(x, z);
            self.ai[i].car.place(x, z, th, 0.0);
            self.ai[i].car.settle(Some(h));
            if let Some(st) = self.st.as_mut() {
                let c = &mut st.cars[i]; c.s = s_new; c.v = 0.0; c.lap = lap; c.lane = lane; c.tlane = lane;
                if i < st.bk.prev_s.len() { st.bk.prev_s[i] = s_new; }
            }
            if i < self.race.ai_lap_prev.len() { self.race.ai_lap_prev[i] = lap; self.race.ai_lapt0[i] = self.player.car.t; }
        }
        self.race.grid = prank;
        eprintln!("  GRID (from your practice best {}):", if qtime.is_finite() { format!("{qtime:.3} s") } else { "none: last".into() });
        for (p, (id, t)) in entr.iter().enumerate() { eprintln!("   P{}  {}", p + 1, if *id == 0 { "You".to_string() } else { format!("AI {id} ({t:.1} s)") }); }
        prank
    }

    pub fn ai_states(&self) -> Vec<(u8, u8, bool)> { self.st.as_ref().map(|s| s.flags.iter().map(|f| (f.rep.0, f.cool_st.0, f.out)).collect()).unwrap_or_default() }
    pub fn field_engk(&self) -> f64 { self.engk }
    pub fn classic_free_at(&self, x: f64, z: f64) -> Option<(usize, f64, f64, f64, f64)> {
        let (w, t) = self.cfg.ground.classic_frame()?;
        let r = w.locate_any_u(x, z)?; let node = r.4;
        let (sec, f) = ((node - 1) / t.ref_sub + 1, (((node - 1) % t.ref_sub) as f64 + r.5) / t.ref_sub as f64);
        let fi = t.free_interval(sec, f, r.0, r.0);
        Some((sec, f, r.0, fi.0, fi.1))
    }
    pub fn lap_length(&self) -> f64 { self.cfg.ground.lap_length().unwrap_or(self.cline.total) }
    pub fn ground_report(&self) -> String { self.cfg.ground.report() }
    pub fn syms(&self) -> &[String] { &self.syms }

    pub fn autodrive_next(&mut self) -> Input {
        if let Some(d) = &self.pad { return d.input(self.player.car.t); }
        let rs = if self.aid.on { 4.0 } else { self.ad_cfg.recover_s };
        if rs > 0.0 && self.race.go && !self.race.done && !self.wreck.active && (!self.aid.on || self.player.car.t > 3.0) {
            self.ad_slow = if self.player.car.v.abs() < 0.5 { self.ad_slow + self.cfg.dt.max(0.0) } else { 0.0 };
            if self.ad_slow >= rs { self.recover(); self.ad_slow = 0.0; self.ad_recoveries += 1; }
        }
        if let (Some(pf), true) = (self.rc.pit.as_ref(), self.pitx.rail.is_some()) {
            let owed = self.race.inc.live && self.race.inc.pending(0);
            let hurt = self.race.pits.is_some() && self.pitx.rail_stop.is_some() && self.race.go && (!self.aid.on || self.aid.pitstop) && self.pre.damage.iter().sum::<f64>() + self.pre.engine >= 0.01;
            self.pitx.stop = hurt || self.race.pits.as_ref().is_some_and(|p| p.p.st == 1);
            if owed || self.pitx.stop { self.pitx.mode = true; }
            else if self.pitx.mode {
                let c = &self.player.car; let (sg, _, h) = pf.tlocate(c.x, c.z, self.pitx.ph); self.pitx.ph = h;
                let past = racer_ai::jmod(sg - pf.pit_end, pf.tlap);
                if past > 30.0 && past < 200.0 { self.pitx.mode = false; }
            }
        }
        self.autodrive()
    }
    pub fn autodrive(&self) -> Input { if std::env::var("RACER_AUTODRIVE_STANDIN").is_ok() { self.autodrive_standin() } else { self.autodrive_julia() } }
    pub fn autodrive_standin(&self) -> Input {
        let l = &self.rc.line; let c = &self.player.car;
        let (s, lane) = project(l, c.x, c.z, None);
        let tv = match &self.rc.k.prof {
            Some((fs, fv)) => { let kk = clamp((racer_ai::fint(racer_ai::jmod(s + 5.0, l.total) / fs[1]) + 1) as f64, 1.0, fv.len() as f64) as usize; fv[kk - 1] * 0.85 }
            None => 40.0,
        };
        let args = racer_ai::controller::CtlArgs { power: 1.0, pp: self.rc.k.pp, amax: self.rc.k.amax_steer, lo: f64::NEG_INFINITY, hi: f64::INFINITY, holdwall: false,
                                                   la_max: f64::INFINITY, vlat: f64::INFINITY, pathk: false, steerln: false };
        let (thr, brk, st) = racer_ai::controller::controller(l, &self.rc.ctl, s, lane, 0.0, tv, c.x, c.z, c.theta, c.v, self.player.yaw(), &args);
        Input { throttle: thr, brake: brk, steer: st, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true }
    }
    pub fn autodrive_julia(&self) -> Input {
        let c = &self.player.car;
        let pit_mode = self.pitx.mode && self.pitx.rail.is_some();
        let l = if pit_mode { if self.pitx.stop { self.pitx.rail_stop.as_ref().or(self.pitx.rail.as_ref()).unwrap() } else { self.pitx.rail.as_ref().unwrap() } } else if self.aid.on && self.ad_fork.is_some() { self.ad_fork.as_ref().unwrap() } else { self.ad_line.as_ref().unwrap_or(&self.cline) };
        let (s, lane) = project(l, c.x, c.z, None);
        let mu = self.tt.mu.iter().cloned().fold(f64::INFINITY, f64::min);
        let ad = &self.ad_cfg;
        let aid = self.aid.on;
        let mut vt = ad.v;
        let prof_pace = if ad.prof_pace > 0.0 { ad.prof_pace } else if aid { self.aid.pace } else { 0.0 };
        if prof_pace > 0.0 {
            let (s0, _) = project(&self.cline, c.x, c.z, None);
            if ad.plan_profile {
                if let Some((fs, fv)) = &self.rc.k.prof {
                    let k = clamp((racer_ai::fint(racer_ai::jmod(s0 + 2.0 * c.v, self.cline.total) / (fs[1] - fs[0])) + 1) as f64, 1.0, fv.len() as f64) as usize;
                    vt = if aid { prof_pace * fv[k - 1] } else { vt.min(prof_pace * fv[k - 1]) };
                }
            } else {
                let (ds, fv) = self.ad_prof.get_or_init(|| curvature_profile(&self.cline, ad.amax, 74.0, 12.0));
                let k = clamp((racer_ai::fint(racer_ai::jmod(s0 + 2.0 * c.v, self.cline.total) / ds) + 1) as f64, 1.0, fv.len() as f64) as usize;
                vt = if aid { prof_pace * fv[k - 1] } else { vt.min(prof_pace * fv[k - 1]) };
            }
        }
        if aid && ad.prof_pace <= 0.0 {
            if let Some((fs, fv)) = self.aid.lap_profile(&self.cline, self.race.laps) {
                let (s0, _) = project(&self.cline, c.x, c.z, None);
                let k = clamp((racer_ai::fint(racer_ai::jmod(s0 + 5.0, self.cline.total) / fs[1]) + 1) as f64, 1.0, fv.len() as f64) as usize;
                vt = fv[k - 1];
                if !pit_mode { if let Some(fl) = self.ad_fork.as_ref() { if let Some(fp) = self.aid.fork_profile(&self.cline, fl, &self.ad_fork_spans) {
                    vt = if fp.on[k - 1] { let (sf, _) = project(fl, c.x, c.z, None); fp.fork_at(fl.total, sf + 5.0) } else { fp.v[k - 1] };
                } } }
            }
        }
        vt *= mu.powf(2.0);
        if pit_mode { if let Some(pf) = self.rc.pit.as_ref() {
            let (sg, _, _) = pf.tlocate(c.x, c.z, self.pitx.ph);
            for j in 0..=30 { let ds = 10.0 * j as f64; if racer_ai::jmod(sg + ds - self.pitx.win.0, pf.tlap) > self.pitx.win.1 { continue; } let lv = pf.pit_lspeed(sg + ds); if lv.is_finite() { vt = vt.min((lv * lv + 2.0 * 7.0 * ds).sqrt()); } }
        } }
        let mut stall_brake = false;
        if pit_mode && self.pitx.stop { if let Some(pf) = self.rc.pit.as_ref() { if let Some((sd, _)) = self.pitx.stall.as_ref().map(|st| (st.sd, st.sl)).or_else(|| pf.stall_at(0)) {
            let (sg, _, _) = pf.tlocate(c.x, c.z, self.pitx.ph);
            let ahead = racer_ai::jmod(sg - sd + pf.tlap / 2.0, pf.tlap) - pf.tlap / 2.0;
            let mut ahead = -ahead;
            if let Some(st) = self.pitx.stall.as_ref() { let (a, b) = st.local(c.x, c.z); if a.abs() < 25.0 && b.abs() < 8.0 { ahead = -a; } }
            let serving = self.race.pits.as_ref().is_some_and(|p| p.p.st == 1);
            if serving || (ahead > -4.0 && ahead < 300.0) { vt = vt.min((2.0 * 5.0 * (ahead - 0.5).max(0.0)).sqrt()); }
            if serving { vt = 0.0; }
            if self.pitx.stall.is_some() && (serving || (ahead > -1.5 && ahead < 1.0)) { stall_brake = true; }
        } } }
        if ad.traffic || aid {
            let (s0, lat0) = project(&self.cline, c.x, c.z, None);
            for a in &self.ai {
                let (as_, al) = project(&self.cline, a.car.x, a.car.z, None);
                let gap = racer_ai::jmod(as_ - s0 + self.cline.total / 2.0, self.cline.total) - self.cline.total / 2.0;
                if !(0.0 < gap && gap < 40.0 && (al - lat0).abs() < 2.2) { continue; }
                vt = vt.min((a.car.v + (gap - 12.0) / 2.0).max(0.0));
            }
        }
        if pit_mode && std::env::var("RACER_PITRAIL_DBG").is_ok() && (c.t * 60.0).round() as i64 % 30 == 0 { eprintln!("  [railDBG] t {:.1} s {:.1} lane {:.2} vt {:.1} v {:.1} x {:.1} z {:.1}", c.t, s, lane, vt, c.v, c.x, c.z); }
        let pp = aid && self.aid.use_pp(self.x55.as_ref().is_some_and(|x| !x.radial));
        let args = racer_ai::controller::CtlArgs { power: 1.0, pp, amax: self.rc.k.amax_steer, lo: f64::NEG_INFINITY, hi: f64::INFINITY, holdwall: false,
                                                   la_max: f64::INFINITY, vlat: f64::INFINITY, pathk: false, steerln: false };
        let (mut thr, brk, st) = racer_ai::controller::controller(l, &self.rc.ctl, s, lane, 0.0, vt, c.x, c.z, c.theta, c.v, self.player.yaw(), &args);
        thr = clamp(thr, 0.0, 1.0);
        if aid && thr > 0.0 {
            let (u, v, _, _, wrl, wrr) = self.player.telemetry();
            let f = crate::aidrive::AiDrive::tc(u, v, wrl, wrr, c.set.rw_r);
            if f.is_finite() && f < 1.0 { thr *= f; }
        }
        let (thr, brk) = if stall_brake { (0.0, 1.0) } else { (thr, brk) };
        Input { throttle: thr, brake: clamp(brk, 0.0, 1.0), steer: clamp(st, -1.0, 1.0), clutch: 0.0, shift_up: false, shift_down: false, autoshift: true }
    }
    pub fn prepare_autodrive(&mut self, tracks: &Path) {
        self.ad_line = None; self.ad_fork = None; self.ad_fork_spans.clear();
        let dbg = std::env::var("RACER_SESSION_ADDEBUG").is_ok();
        let Some(dl) = crate::adline::read_lp_dlat(&tracks.join(&self.cfg.track).join("race.lp")) else { if dbg { eprintln!("  [autodrive] no race.lp under {}", tracks.display()); } return };
        let Some((w, t)) = self.cfg.ground.classic_frame() else { if dbg { eprintln!("  [autodrive] ground has no classic frame"); } return };
        if w.aligned.len() > 3 { let mut l = racer_ai::line::rail_from_aligned(&w.aligned, &|_, _| 0.0); if l.y.len() == self.rc.line.y.len() { l.y = self.rc.line.y.clone(); } self.cline = l; }
        let off = crate::adline::offsets(&self.cline, w, t, &dl);
        if std::env::var("RACER_SESSION_ADDEBUG").is_ok() { let m: Vec<usize> = (0..off.1.len()).filter(|&k| off.1[k].abs() > 0.1).collect(); eprintln!("  [autodrive] {} offsets over 0.1 m, max {:.2}", m.len(), off.1.iter().fold(0.0f64, |a, b| a.max(b.abs()))); }
        self.ad_line = crate::adline::line(&self.cline, &off);
        self.ad_fork = if std::env::var("RACER_AIDRIVE_FORK").is_ok_and(|v| v == "0") { None } else {
            crate::adline::fork_line(&self.cline, w, t, &dl, &off).map(|(l, sp)| { if dbg { eprintln!("  [autodrive] the AI drive bypasses CLINE's detour at s {sp:?} (FIX R-21)"); } self.ad_fork_spans = sp; l })
        };
        self.pitx.rail = None;
        if let Some(pf) = self.rc.pit.as_ref() {
            if let Some((l, w)) = crate::pitrun::pit_rail(pf, self.ad_line.as_ref().unwrap_or(&self.cline), None) { self.pitx.rail = Some(l); self.pitx.win = w;
                self.pitx.rail_stop = self.pitx.stall.as_ref().map(|st| (st.sd, st.sl)).or_else(|| pf.stall_at(0)).and_then(|st| crate::pitrun::pit_rail(pf, self.ad_line.as_ref().unwrap_or(&self.cline), Some(st))).map(|r| r.0); }
        }
    }
    pub fn engine_power(&self) -> f64 { self.pre.engine_power() }
    pub fn result_text(&self, track: &str) -> Option<String> {
        let t = self.player.car.t;
        let ri = self.race.finish.clone().or_else(|| self.race.left(t))?;
        let names = self.names();
        let mut text = ri.render(track, &|id| if id == 0 { "You".into() } else { names.get(id as usize - 1).cloned().unwrap_or_else(|| format!("AI {id}")) }, &racer_race::Compat::julia());
        if let Some(n) = &self.net {
            let mine = (self.race.laps, self.race.finish.as_ref().map(|f| f.t), self.race.prog / self.race.cfg.cl_total, self.race.finish.is_none());
            text += &n.result_block(self.race.green_t, mine);
        }
        text += &self.pit_report();
        Some(text)
    }
    pub fn names(&self) -> Vec<String> {
        let specs = if !self.specs.is_empty() { self.specs.clone() } else {
            let t = std::fs::read_to_string(&self.cfg.cfg_json).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
            t.as_ref().and_then(|v| v["AISPECS"].as_array().cloned()).unwrap_or_default() };
        (0..self.ai.len()).map(|i| specs.get(i % specs.len().max(1)).map(|e| racer_data::names::driver_label(i + 1, e[5].as_str().unwrap_or("?"), e[0].as_str().unwrap_or("?"))).unwrap_or_else(|| format!("AI {}", i + 1))).collect()
    }
    pub fn recover(&mut self) -> bool {
        if self.wreck.active && self.wreck.off.iter().any(|&o| o) && crate::wheeloff::rule_on() {
            eprintln!("racer: [recover] SHIFT+R refused: a wheel has come off -- R restarts the race");
            return false;
        }
        if self.pad.is_some() {
            let (x, z, th) = crate::skidpad::SPAWN; self.respawn_at(x, z, th);
            if let Some(p) = self.race.pits.as_mut() { p.p.st = 0; p.p.left = true; p.p.meatball_dmg = 0.0; p.p.meatball_t = f64::NEG_INFINITY; }
            return true;
        }
        let (cx, cz) = (self.player.car.x, self.player.car.z);
        let (sr, _lane) = project(&self.rc.line, cx, cz, None);
        self.recover_at(sr);
        if !recover_meatball_julia() { if let Some(p) = self.race.pits.as_mut() { p.p.meatball_dmg = 0.0; p.p.meatball_t = f64::NEG_INFINITY; } }
        true
    }

    fn recover_at(&mut self, sr: f64) {
        let (_x, _y, _z, th) = self.rc.line.pose_at(sr, 0.0);
        let (x0, z0) = { let p = self.rc.line.pose_at(sr, 0.0); (p.0, p.2) };
        let (nlx, nlz) = (-sin(th), cos(th));
        let g = &self.cfg.ground;
        let on = |x: f64, z: f64| g.on_road(x, z, th).unwrap_or(true);
        let (mut hi, mut lo) = (0.0f64, 0.0f64);
        while hi < 10.0 && on(x0 + nlx * (hi + 0.5), z0 + nlz * (hi + 0.5)) { hi += 0.5; }
        while lo < 10.0 && on(x0 - nlx * (lo + 0.5), z0 - nlz * (lo + 0.5)) { lo += 0.5; }
        let off = clamp((hi - lo) / 2.0, -5.0, 5.0);
        let (px, pz) = (x0 + nlx * off, z0 + nlz * off);
        self.respawn_at(px, pz, th);
    }

    fn respawn_at(&mut self, px: f64, pz: f64, th: f64) {
        self.player.car.place(px, pz, th, 0.0);
        self.cfg.ground.resync_player(self.player.car.zref);
        let h = self.cfg.ground.z(px, pz);
        self.player.car.settle(Some(h));
        self.cfg.ground.resync_player(self.player.car.zref);
        self.pre = PreStep::default();
        self.bnd = [0.0; 4];
        self.wreck.active = false; self.wreck.body = None; self.wreck.off = [false; 4]; self.wreck.loose.clear();
        self.cfg.ground.classicw_teleported();
        self.rst_pending = true;
        self.race.s_prev = project(&self.rc.line, px, pz, None).0;
    }

    pub fn next_frame(&self) -> usize { self.frame }

    pub fn step(&mut self, input: &Input) -> &World {
        let k = self.frame;
        let held_input;
        let input = if self.stall_hold.is_some() {
            if input.throttle >= 0.05 && input.autoshift { self.stall_hold = None; self.pitx.lines.push("you leave your stall".into()); if self.pitx.log { eprintln!("  [pit] you leave your stall"); } input }
            else { held_input = Input { brake: input.brake.max(1.0), ..input.clone() }; &held_input }
        } else { input };
        self.net_receive();
        if self.net_hold() { self.net_puppet(); self.export(input); self.net_export(); return &self.world; }
        let holding = self.start_hold();
        let held_arm;
        let input = if holding && self.start_lights.as_mut().is_some_and(|s| std::mem::take(&mut s.arm_press)) && input.shift_down {
            held_arm = Input { shift_down: false, ..input.clone() }; &held_arm
        } else { input };
        let mut hold_clock = holding.then(|| (self.player.car.integ.save_clock(), self.player.car.t));
        let frames = self.cfg.feed.as_ref().map(|f| f.frames.clone()).expect("feed");
        let free = self.cfg.free && (self.st.is_some() || self.start_state.is_some());
        let fr_opt: Option<&Frame> = if free { None } else { Some(&frames[k]) };
        let ddt = self.cfg.dt;
        if let Some(fr) = fr_opt {
            let same_layout = self.ix_names.as_ref().map_or(false, |n| Arc::ptr_eq(n, &fr.names));
            if !same_layout { self.ix = Some(Arc::new(dec::Index::new(fr))); self.ix_names = Some(fr.names.clone()); }
        }
        let nai = self.ai.len();
        let rst_frame = self.rst_pending;
        self.cfg.ground.set_classic(self.cfg.sw.classic_walls);
        let t_top = self.player.car.t;
        if fr_opt.is_none() && !self.wreck.hook_done && !self.wreck.active {
            if let Some(ta) = std::env::var("RACER_WRECK_AT").ok().and_then(|v| v.parse::<f64>().ok()) {
                if self.player.car.t >= ta {
                    self.wreck.hook_done = true; self.wreck.active = true; eprintln!("racer: test hook: your car wrecked at t {:.2} s", self.player.car.t);
                    if std::env::var("RACER_WRECK_LOOSE").is_ok_and(|v| v != "0") {
                        self.wreck.off[0] = true;
                        let c = &self.player.car;
                        self.wreck.loose.push(crate::wheeloff::Loose { p: [c.x, c.y, c.z], v: [0.0; 3], spin: 0.0, rate: 0.0, corner: 0 });
                        eprintln!("racer: test hook: {} torn off", crate::wheeloff::NAMES[0]); }
                }
            }
        }
        if fr_opt.is_none() && !self.wreck.hook_off_done {
            if let Some((ta, wi)) = std::env::var("RACER_WHEELOFF_AT").ok().and_then(|v| { let (a, b) = v.split_once(':')?; Some((a.parse::<f64>().ok()?, b.parse::<usize>().ok().or_else(|| crate::wheeloff::NAMES.iter().position(|n| *n == b))?)) }).filter(|w| w.1 < 4) {
                if self.player.car.t >= ta && !self.wreck.off[wi] {
                    self.wreck.hook_off_done = true; self.wreck.off[wi] = true;
                    let c = &self.player.car;
                    self.wreck.loose.push(crate::wheeloff::Loose { p: [c.x, 0.33, c.z], v: [0.0, 2.0, 0.0], spin: 0.0, rate: 0.0, corner: wi });
                    eprintln!("racer: test hook: {} torn off at t={:.2}", crate::wheeloff::NAMES[wi], c.t);
                }
            }
        }
        let wreck_now = self.cfg.sw.wreck && self.wreck.active;
        let (pwx, pwz) = if wreck_now { self.wreck.wv } else { self.player.world_velocity() };
        let mut thr = input.throttle * self.pre.engine_power() * 1.0;
        if let (Some(f), Some(bi), true) = (self.fuel.as_mut(), self.burn_ix, fr_opt.is_none()) {
            if rst_frame { f.refill(); self.player.car.integ.p[bi] = 0.0; }
            else if self.race.go {
                let (w, empty) = f.burn(input.throttle, self.player.car.rpm, ddt, self.player.car.t);
                if let Some(kg) = w { self.player.car.integ.p[bi] = kg; }
                if empty { thr = 0.0; }
            }
        }
        let (mut brk, mut steer, mut lock) = (input.brake, input.steer, 1.0);
        if let Some(x) = self.x55.as_mut() {
            if rst_frame { x.cold_drums(); }
            brk = x.brake(if x.radial { input.brake.clamp(0.0, 1.0) } else { crate::x55::X55::pedal(input.brake) }, self.player.car.v.abs(), if ddt > 1e-4 { ddt } else { 1.0 / 60.0 });
        }
        if let Some(fr) = fr_opt.filter(|f| f.get("sa0.thr").is_some()) {
            let g = |n: &str| fr.get(n).unwrap_or(f64::NAN);
            let differ = !(same(g("sa0.thr"), thr) && same(g("sa0.brk"), brk) && same(g("sa0.st"), steer) && same(g("sa0.lock"), lock));
            if differ && self.cfg.args_from_trace { thr = g("sa0.thr"); brk = g("sa0.brk"); steer = g("sa0.st"); lock = g("sa0.lock"); }
            if differ { self.stats.player_args_differ += 1; if self.stats.player_args_first.is_none() { self.stats.player_args_first = Some((k, [input.throttle, input.brake, input.steer, 1.0], [g("sa0.thr"), g("sa0.brk"), g("sa0.st"), g("sa0.lock")])); } }
        }
        if let (Some(fr), Some(ix)) = (fr_opt, self.ix.as_ref()) {
            if ix.m.contains_key("pq0.0_1") {
                for i in 0..self.player.car.integ.p.len() {
                    if let Some(&j) = ix.m.get(&format!("pq0.{}_{}", i / 64, i % 64 + 1)) { self.player.car.integ.p[i] = fr.vals[j]; }
                }
            }
        }
        if let Some(fr) = fr_opt.filter(|f| f.get("pp0_1").is_some()) {
            let pi = self.player.case.params;
            let vals: Vec<f64> = (1..=8).map(|j| fr.get(&format!("pp0_{j}")).unwrap_or(f64::NAN)).collect();
            for (ix, v) in [pi.Fx_ext, pi.Fy_ext, pi.Mz_ext, pi.CdA_scale, pi.FL_mu_scale, pi.FR_mu_scale, pi.RL_mu_scale, pi.RR_mu_scale].into_iter().zip(vals) {
                if let Some(i) = ix { if !v.is_nan() { self.player.car.integ.p[i] = v; } }
            }
        }
        let damaged_before = self.pre.damage.iter().any(|&d| d > 0.0);
        if !wreck_now {
            let (x, z, th, v, t) = { let c = &self.player.car; (c.x, c.z, c.theta, c.v, c.t) };
            let m = self.mass_ix.map_or(617.0, |i| self.player.car.integ.p[i]);
            let inc_live = !holding && self.race.go && !self.race.done && self.race.cfg.is_race;
            let tt_mu = if self.cfg.sw.tyre_temp {
                if !self.rst_pending {
                    let cam = self.cam_ix.map(|c| [self.player.car.integ.p[c[0]], self.player.car.integ.p[c[1]], self.player.car.integ.p[c[2]], self.player.car.integ.p[c[3]]]);
                    let tc = self.player.car.tc;
                    if let Some(x) = self.x55.as_mut().filter(|x| !x.radial) {
                        if let Some(sl) = self.player.x55_slip() { x.tyre_step(&sl, v, ddt); self.player.x55_write(x.kp, x.muyv); }
                    } else {
                        crate::tyre::step(&mut self.tt, &tc, v, ddt, self.opts.wet as i32, cam, None);
                    }
                }
                match &self.x55 { Some(x) if x.stepped => x.mu, _ => self.tt.mu }
            } else { [1.0; 4] };
            if let (true, Some(fr)) = (self.cfg.sw.tyre_temp, fr_opt) {
                if let Some(t0) = fr.get("tt0_1") { let _ = t0;
                    let mut bad = 0usize;
                    for z in 0..3 { for w in 0..4 {
                        if fr.get(&format!("tt0_{}", w + 4 * z + 1)).map_or(false, |x| x.to_bits() != self.tt.surf[w][z].to_bits()) { bad += 1; }
                        if fr.get(&format!("tt0_{}", 12 + w + 4 * z + 1)).map_or(false, |x| x.to_bits() != self.tt.carc[w][z].to_bits()) { bad += 1; }
                    } }
                    if bad > 0 && self.stats.tt_first.is_none() {
                        for z in 0..3 { for w in 0..4 { for (o, arr) in [(0usize, &self.tt.surf), (12, &self.tt.carc)] {
                            let tv = fr.get(&format!("tt0_{}", o + w + 4 * z + 1)).unwrap_or(f64::NAN);
                            if tv.to_bits() != arr[w][z].to_bits() { eprintln!("      [tt first diff] k={k} {} tyre {w} zone {z}: mine {:?} trace {:?}; v {:?} tc {:?} t {:?}", if o == 0 { "surf" } else { "carc" }, arr[w][z], tv, self.player.car.v, self.player.car.tc[w], self.player.car.t); }
                        } } }
                    }
                    self.stats.tt_cmp.0 += 1; if bad > 0 { self.stats.tt_cmp.1 += 1; if self.stats.tt_first.is_none() { self.stats.tt_first = Some(k); } }
                }
            }
            if self.opts.wet > 1 { self.player.wheel_mux(crate::wet::wet_mux(self.opts.wet)); }
            if let Some(pr) = self.pre.compute(&mut *self.cfg.ground, x, z, th, v, t, ddt, (pwx, pwz), m, inc_live, tt_mu, self.bnd) {
                let pi = self.player.case.params;
                let slots = [pi.Fx_ext, pi.Fy_ext, pi.Mz_ext, pi.CdA_scale, pi.FL_mu_scale, pi.FR_mu_scale, pi.RL_mu_scale, pi.RR_mu_scale];
                let mine = [pr.fx, pr.fy, pr.mz, pr.cda, pr.mu[0], pr.mu[1], pr.mu[2], pr.mu[3]];
                if fr_opt.is_some() {
                    let own_of = |j: usize| match j { 0..=2 => self.cfg.sw.classic_walls, 4..=7 => self.cfg.sw.tyre_temp, _ => false };
                    if std::env::var("RACER_SESSION_PREDBG").is_ok() && (k < 8 || k % 2000 == 0 || (std::env::var("RACER_SESSION_PREDBG_AT").ok().and_then(|s| s.parse::<usize>().ok()).map_or(false, |a| k + 3 >= a && k <= a + 3))) {
                        let tv: Vec<f64> = slots.iter().map(|sl| sl.map_or(f64::NAN, |i| self.player.car.integ.p[i])).collect();
                        eprintln!("      [pre] k={k} trace {:?}\n                 mine  {:?}", tv, mine);
                        eprintln!("      [tt] v={:e} tc0={:?} carc0={:?} t={:?}", self.player.car.v, self.player.car.tc[0], self.tt.carc[0], self.player.car.t);
                    }
                    for (j, (sl, mv)) in slots.iter().zip(mine).enumerate() {
                        let Some(i) = *sl else { continue };
                        let tv = self.player.car.integ.p[i];
                        if tv.is_nan() { continue; }
                        self.stats.pre_cmp[j].0 += 1;
                        if (tv - mv).abs() > 1e-9 * (1.0 + tv.abs()) { self.stats.pre_cmp[j].1 += 1; if self.stats.pre_first.is_none() { self.stats.pre_first = Some((k, j)); } }
                        if own_of(j) { self.player.car.integ.p[i] = mv; }
                    }
                } else {
                    for (sl, mv) in slots.iter().zip(mine) { if let Some(i) = *sl { self.player.car.integ.p[i] = mv; } }
                    self.ev_pending.extend(pr.events);
                }
            }
        }
        if self.cfg.sw.wreck && !wreck_now && !rst_frame { self.wreck_rule(damaged_before); }
        if self.cfg.sw.wreck && !wreck_now && self.wreck.active && self.pre.last[3] > 1.0e3 && self.player.car.v.abs() > 1.0 {
            let (x, z, th, v) = { let c = &self.player.car; (c.x, c.z, c.theta, c.v) };
            let mut gone = Vec::new();
            if self.bnd[3] > 1.0e4 {
                let (nx, nz) = self.cfg.ground.fence_normal();
                gone.extend(crate::wheeloff::wall_tears(x, z, th, v, nx, nz, &self.wreck.off));
                for &i in &gone { self.wreck.loose.push(crate::wheeloff::off_wall(x, z, th, v, nx, nz, i)); }
            }
            for &i in &gone { self.wreck.off[i] = true; }
            let g = &self.cfg.ground;
            let near = |wx: f64, wz: f64| g.hard_solids_near(wx, wz, 0.35);
            for i in crate::wheeloff::solid_tears(x, z, th, v, &self.wreck.off, &near) {
                let (nx, nz) = crate::wheeloff::solid_normal(x, z, th, v, i, &near);
                self.wreck.loose.push(crate::wheeloff::off_solid(x, z, th, v, nx, nz, i));
                self.wreck.off[i] = true; gone.push(i);
            }
            for i in gone { eprintln!("racer: [WRECK] {} torn off at {:.0} km/h", crate::wheeloff::NAMES[i], v.abs() * 3.6); }
        }
        let wreck_now = wreck_now || (self.cfg.sw.wreck && self.wreck.active && std::env::var("RACER_SESSION_WRECK_SAMEFRAME").is_ok());
        if wreck_now {
            self.wreck_frame(input, ddt, fr_opt);
        } else {
        self.cfg.ground.set_player_heading(self.player.car.theta);
        self.cfg.ground.begin(k, 0);
        {
            let g = &mut self.cfg.ground;
            let mut gz = |x: f64, z: f64| g.z(x, z);
            self.player.car.step(thr, brk, steer, ddt, input.clutch, input.shift_up, input.shift_down, !input.autoshift, lock, &mut gz);
        }
        if self.cfg.sw.classic_walls && !rst_frame {
            let mut cw = self.player.cw_car();
            if self.cfg.ground.player_clamp(&mut cw) { self.player.apply_cw(&cw); }
        }
        }
        if self.cfg.sw.classic_walls {
            let (c, lw) = (&self.player.car, &self.rc.line);
            let lat = project(lw, c.x, c.z, None).1;
            if let Some(b) = self.cfg.ground.fence(c.x, c.z, c.v, c.theta, ddt, (pwx, pwz), self.wreck.active, lat) { self.bnd = b; }
        }
        if self.cfg.walls_from_trace { if let Some(fr) = fr_opt { self.adopt(0, fr, k); } }
        if let Some(e) = self.eng.as_mut() {
            let c = &self.player.car;
            if wreck_now { e.step(0.0, 0.0, 0.0, if ddt > 1e-4 { ddt } else { 1.0 / 60.0 }); } else { e.step(c.rpm, thr, c.v, if ddt > 1e-4 { ddt } else { 1.0 / 60.0 }); }
        }
        if !self.wreck.loose.is_empty() {
            let g = &self.cfg.ground;
            crate::wheeloff::step_loose(&mut self.wreck.loose, if ddt > 1e-4 { ddt } else { 1.0 / 60.0 }, &|x, z| g.loose_z(x, z));
        }
        if let Some((clock, t)) = hold_clock.take() { self.player.car.integ.restore_clock(clock); self.player.car.t = t; }
        let line = self.rc.line.clone();
        let mut new_s = vec![0.0; nai]; let mut new_lane = vec![0.0; nai];
        if nai > 0 && !holding {
            let ix_ = self.ix.clone();
            let d_opt = fr_opt.map(|fr| dec::read(fr, ix_.as_ref().unwrap(), &self.mt).expect("decision record"));
            let rdr_opt = fr_opt.map(|fr| dec::Rd { ix: ix_.as_ref().unwrap(), v: &fr.vals });
            let plaps = match &rdr_opt { Some(r) => if r.has("you.laps") { r.g("you.laps") as i64 } else { 0 }, None => self.race.laps };
            let simt = self.player.car.t;
            let ppr = project(&line, self.player.car.x, self.player.car.z, None);
            let pv = self.player.car.v;
            let first = self.st.is_none();
            let prev_s: Vec<f64> = match (&self.st, &self.start_state) { (Some(s), _) | (None, Some(s)) => s.cars.iter().map(|a| a.s).collect(), (None, None) => d_opt.as_ref().expect("the first frame needs the trace").st.cars.iter().map(|a| a.s).collect() };
            for i in 0..nai {
                let (s, lat) = project(&line, self.ai[i].car.x, self.ai[i].car.z, Some(prev_s[i]));
                new_s[i] = s; new_lane[i] = lat;
            }
            let ph: Vec<racecraft::Phys> = (0..nai).map(|i| { let c = &self.ai[i]; let (tu, tv, _r, wf, wrl, wrr) = c.telemetry();
                racecraft::Phys { x: c.car.x, z: c.car.z, th: c.car.theta, v: c.car.v, yaw: c.yaw(), tu, tv, wf, wrl, wrr } }).collect();
            if first {
                let mut s = match (&d_opt, self.start_state.take()) {
                    (_, Some(s)) => { self.mt = s.rng2.clone(); s }
                    (Some(d), None) => {
                        racer_ai::field::advance(&mut self.mt, nai, true);
                        if !self.rc.pk.is_race { for _ in 0..nai { self.mt.rand(); } }
                        let mut s = d.st.clone(); s.rng2 = self.mt.clone(); s }
                    (None, None) => unreachable!("the first frame needs the trace or a start state"),
                };
                s.own_pit = self.rc.pit.is_some();
                s.bk.prev_s = s.cars.iter().map(|a| a.s).collect(); s.bk.player_laps = plaps; s.bk.sim_t = simt;
                for i in 1..=nai {
                    if !s.flags[i - 1].inpit { s.bk.progt.insert(i, (s.clock, s.cars[i - 1].lap as f64 * self.rc.line.total + s.cars[i - 1].s)); }
                    if let (Some(pf), true) = (&self.rc.pit, s.flags[i - 1].rep.0 == racer_ai::branches::rep::STALL) {
                        if let Some(stl) = pf.stall(i as i64) { s.bk.pith.insert(i, pf.stall_hint(stl)); }
                    }
                }
                self.rt.prev_abs = (1..=nai).map(|i| { let nm = format!("decc{i}.abs_sum"); match &rdr_opt { Some(rdr) if rdr.has(&nm) => rdr.g(&nm), _ => 0.0 } }).collect(); s.bk.abs = self.rt.prev_abs.clone();
                self.st = Some(s);
            } else {
                let s = self.st.as_mut().unwrap();
                s.bk.prev_s = prev_s.clone();
                s.ddt = ddt; s.ppr = ppr; s.pv = pv; s.ph = ph.clone();
                for i in 0..nai {
                    s.cars[i].s = new_s[i]; s.cars[i].v = self.ai[i].car.v; s.cars[i].lane = new_lane[i];
                    let fl = &mut s.flags[i];
                    match &d_opt {
                        Some(d) => { let tf = &d.st.flags[i]; fl.dsq = tf.dsq; fl.dsqn = tf.dsqn; fl.bfp = tf.bfp; fl.onroad = tf.onroad; }
                        None => { let dq = self.race.inc.dsq.contains_key(&(i as i64 + 1)); fl.dsq = dq; fl.dsqn = dq; fl.bfp = self.race.inc.pending(i as i64 + 1); fl.onroad = self.onroad_end[i]; }
                    }
                }
                s.bk.player_laps = plaps; s.bk.sim_t = simt; s.bk.upset = self.rt.prev_upset.clone();
                let tabs: Vec<f64> = match &rdr_opt { Some(rdr) => (1..=nai).map(|i| { let nm = format!("decc{i}.abs_sum"); if rdr.has(&nm) { rdr.g(&nm) } else { 0.0 } }).collect(), None => self.rt.prev_abs.clone() };
                s.bk.abs.resize(nai, 0.0); s.bk.hit = vec![false; nai];
                for i in 0..nai { let dd = tabs[i] - self.rt.prev_abs.get(i).copied().unwrap_or(0.0); if dd > 0.0 { s.bk.abs[i] += dd; s.bk.hit[i] = true; } }
                self.rt.prev_abs = tabs;
                if free && self.from_data {
                    for i in 0..nai { if s.flags[i].rep.0 == 0 { if let Some(b) = s.bk.bf_served.get_mut(i) { *b = false; } } }
                    for h in self.pitx.dmg_at.iter_mut() {
                        if !h.3 && h.1 >= 1 && h.1 <= nai && s.clock >= h.0 {
                            h.3 = true; self.ledger.dmg_at(h.1 as i64, h.2);
                            if self.pitx.log { let l = format!("t {:.1} AI {} damaged by the test hook ({} m/s)", s.clock, h.1, h.2); eprintln!("  [pit] {l}"); self.pitx.lines.push(l); }
                        }
                    }
                }
                if rdr_opt.as_ref().map_or(true, |r| !r.has("decc1.abs_sum")) {
                    for i in 0..nai {
                        let sum = self.ledger.abs.get(&(i as i64 + 1)).map_or(0.0, |a| a.0);
                        if sum != s.bk.abs[i] { s.bk.hit[i] = true; }
                        s.bk.abs[i] = sum;
                    }
                }
                let _ = book::pre_step(&self.rc, s);
                book::latv_push(&self.rc, s, 0, simt, ppr.1);
                for i in 0..nai { let lane = s.cars[i].lane; book::latv_push(&self.rc, s, i as i64 + 1, simt, lane); }
                if let Some(d) = d_opt.as_ref() { for i in 0..nai {
                    let (a, b) = (s.flags[i], d.st.flags[i]);
                    if !b.out_t.is_nan() && a.out_t.is_nan() { s.flags[i].out_t = b.out_t; s.flags[i].rec = false; s.flags[i].refresh(); self.stats.injected_retire += 1; }
                    if b.rep.0 == racer_ai::branches::rep::LIMP && a.rep.0 == 0 { s.flags[i].rep = b.rep; s.flags[i].refresh(); self.stats.injected_limp += 1; }
                } }
            }
            let others = self.net_others(&line);
            let s = self.st.as_mut().unwrap();
            s.others = others;
            s.bk.grass = vec![false; nai];
            let onroad_next: Vec<bool> = match (free, frames.get(k + 1)) {
                (false, Some(f2)) => { let ix2 = dec::Index::new(f2); (1..=nai).map(|i| { let nm = format!("decc{i}.onroad"); ix2.m.get(&nm).map_or(true, |&j| f2.vals[j] != 0.0) }).collect() }
                _ => vec![true; nai],
            };
            let mut onroad_next = onroad_next;
            self.onroad_end = onroad_next.clone();
            let g = &mut self.cfg.ground;
            let ai = &mut self.ai;
            let ai_x55 = &mut self.ai_x55;
            let walls = self.cfg.glue_solids;
            let vend0 = vec![f64::NAN; nai];
            let (led, rc_, lcfg) = (&mut self.ledger, &self.rc, ledger_cfg(&self.rc));
            let (mut crashes, mut solid_incs): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
            let (wet, wet_mux) = (self.opts.wet, crate::wet::wet_mux(self.opts.wet));
            let mut hook = |i: usize, o: &racecraft::Out, st: &mut racecraft::State| -> Stepped {
                let c = &mut ai[i - 1];
                g.begin(k, i);
                { let mut gz = |x: f64, z: f64| g.z(x, z); c.car.step(o.thr, o.brk, o.st, ddt, 0.0, false, false, false, 1.0, &mut gz); }
                {
                    let v = c.car.v;
                    let w = if wet > 1 { crate::wet::wet_mu(wet, v) } else { 1.0 };
                    match ai_x55.get_mut(i - 1).and_then(|x| x.as_mut()) {
                        Some(x) => {
                            if let Some(sl) = c.x55_slip() { x.tyre_step(&sl, v, ddt); c.x55_write(x.kp, x.muyv); }
                            c.wheel_mu([w * x.mu[0], w * x.mu[1], w * x.mu[2], w * x.mu[3]]);
                        }
                        None => if wet > 1 { c.wheel_mu([w; 4]); }
                    }
                    if wet > 1 { c.wheel_mux(wet_mux); }
                }
                if free { if let Some(on) = g.on_road(c.car.x, c.car.z, c.car.theta) { onroad_next[i - 1] = on; } }
                if !onroad_next[i - 1] && c.car.v > 2.5 {
                    let u = st.rng1.rand();
                    let (cv, th) = (c.car.v, c.car.theta);
                    c.bump(-GRASS_DRAG * cv * cos(th) * ddt, -GRASS_DRAG * cv * sin(th) * ddt, (2.0 * u - 1.0) * GRASS_SLIP * ddt);
                }
                if walls {
                    let wv = c.world_velocity();
                    if let Some((o, cl, crash, soft)) = g.ai_solid_hit(c.car.x, c.car.z, c.car.theta, c.car.v, wv) {
                        {
                            let mut out = crash;
                            if cl > 1.0 && !soft { solid_incs.push(i); }
                            if !crash && cl > ABS_ONSET && !soft {
                                let el = limp_elig(rc_, st, i);
                                out = led.solid_hit(&lcfg, i as i64, cl, el).flag == 2;
                            }
                            if out { crashes.push(i); }
                        }
                        c.bump(o[0], o[1], o[2]);
                    }
                }
                Stepped { vend: c.car.v }
            };
            let served_before: Vec<bool> = (0..nai).map(|i| s.bk.bf_served.get(i).copied().unwrap_or(false)).collect();
            let had_abs: Vec<bool> = s.bk.abs.iter().map(|a| *a > 0.0).collect();
            let outs = racecraft::decide_hooked(&self.rc, s, &vend0, Some(&mut hook));
            drop(hook);
            for i in 0..nai { if had_abs[i] && s.bk.abs[i] == 0.0 { self.ledger.clear(i as i64 + 1); } }
            if free {
                for &i in &crashes {
                    let f = &mut s.flags[i - 1];
                    if self.rc.pk.nosnap && self.rc.pk.nosnap_upset && f.out_t.is_nan() { f.out_t = s.clock; f.rec = false; f.refresh(); }
                }
                let t = self.player.car.t;
                for &i in &solid_incs { self.ev_pending.push(Ev::Inc { car: i as i64, pts: 2, t }); }
            }
            if free && self.from_data {
                for i in 0..nai {
                    if s.bk.bf_served.get(i).copied().unwrap_or(false) && !served_before[i] { self.ev_pending.push(Ev::Serve { car: i as i64 + 1 }); }
                    self.ev_pending.push(Ev::Lap { car: i as i64 + 1, lap: s.cars[i].lap });
                }
                if self.pitx.log {
                    while self.pitx.prev.len() < nai { self.pitx.prev.push((0, 0, false)); }
                    for i in 0..nai {
                        let f = &s.flags[i]; let now = (f.rep.0, f.cool_st.0, f.out);
                        if now != self.pitx.prev[i] {
                            let (rn, cn) = (["", "limp", "ppit", "dt", "dtpit", "rpit", "service", "stall", "pitout"], ["", "cool", "pit", "stop", "parked"]);
                            let l = format!("t {:.1} AI {}: repair {} cool {}{}", s.clock, i + 1, rn.get(now.0 as usize).copied().unwrap_or("?"), cn.get(now.1 as usize).copied().unwrap_or("?"), if now.2 { " OUT" } else { "" });
                            eprintln!("  [pit] {l}"); self.pitx.lines.push(l); self.pitx.prev[i] = now;
                        }
                    }
                }
            }
            if free {
                self.onroad_end = onroad_next.clone();
                let t = self.player.car.t; let live = self.race.go && !self.race.done && self.race.cfg.is_race;
                for i in 0..nai {
                    let off = !onroad_next[i] && self.ai[i].car.v > 3.0 && live;
                    if off && !self.ai_off[i] { self.ev_pending.push(Ev::Inc { car: i as i64 + 1, pts: 1, t }); }
                    self.ai_off[i] = off;
                }
            }
            for (i, o) in outs.iter().enumerate() { if let Some(o) = o { if i < self.ai_steer.len() { self.ai_steer[i] = o.0.st; } } }
            self.stats.oos_cars += outs.iter().filter(|o| o.is_none()).count() as u64;
            for x in s.bk.own.iter_mut() { *x = (None, None); }
            let plead = (self.player.car.x, self.player.car.z, self.player.car.theta, self.player.car.v);
            for i in 0..nai {
                if !onroad_next[i] { continue; }
                let mut leads = vec![plead];
                for j in 0..nai { if j != i { let c = &self.ai[j].car; leads.push((c.x, c.z, c.theta, c.v)); } }
                let c = &self.ai[i].car;
                let tw = draft_tow(c.x, c.z, c.theta, c.v, &leads, RAI_DRAFT_LEN);
                if tw > 0.0 { let th = c.theta; self.ai[i].bump(tw * cos(th) * ddt, tw * sin(th) * ddt, 0.0); }
            }
            for a in 0..nai.saturating_sub(1) {
                for b in a + 1..nai {
                    let (pa, pb) = (&self.ai[a].car, &self.ai[b].car);
                    let (dx, dz) = (pb.x - pa.x, pb.z - pa.z); let dd = hypot(dx, dz);
                    if dd < 1e-3 || dd > racer_glue::contact::contact_d(dx, dz, dd, pa.theta, pb.theta) { continue; }
                    let (nx, nz) = (dx / dd, dz / dd);
                    let vrel = (pa.v * cos(pa.theta) - pb.v * cos(pb.theta)) * nx + (pa.v * sin(pa.theta) - pb.v * sin(pb.theta)) * nz;
                    if vrel <= 0.2 { continue; }
                    if vrel > ABS_ONSET {
                        let lc = ledger_cfg(&self.rc); let dv2 = (vrel / 2.0) * (vrel / 2.0);
                        let (clk, ea, eb) = { let s = self.st.as_ref().unwrap(); (s.clock, limp_elig(&self.rc, s, a + 1), limp_elig(&self.rc, s, b + 1)) };
                        self.ledger.dmg_add(&lc, clk, a as i64 + 1, b as i64 + 1, dv2, ea);
                        self.ledger.dmg_add(&lc, clk, b as i64 + 1, a as i64 + 1, dv2, eb);
                    }
                    let imp = clamp(1.45 * vrel * 280.0 / 560.0, 0.0, 4.0);
                    self.ai[a].bump(-imp * nx, -imp * nz, clamp(-imp * 0.04, -0.6, 0.6));
                    self.ai[b].bump(imp * nx, imp * nz, clamp(imp * 0.04, -0.6, 0.6));
                }
            }
            if let Some(n) = self.net.as_ref().filter(|n| n.ishost) {
                let me = n.my_id();
                for d in n.drawn.iter().filter(|d| d.id < racer_net::AI_ID0 && d.id != me) {
                    for a in 0..nai {
                        let pa = &self.ai[a].car;
                        let (dx, dz) = (d.x - pa.x, d.z - pa.z); let dd = hypot(dx, dz);
                        if dd < 1e-3 || dd > racer_glue::contact::contact_d(dx, dz, dd, pa.theta, d.yaw) { continue; }
                        let (nx, nz) = (dx / dd, dz / dd);
                        let vrel = (pa.v * cos(pa.theta) - d.v * cos(d.yaw)) * nx + (pa.v * sin(pa.theta) - d.v * sin(d.yaw)) * nz;
                        if vrel <= 0.2 { continue; }
                        let imp = clamp(1.45 * vrel * 280.0 / 560.0, 0.0, 4.0);
                        self.ai[a].bump(-imp * nx, -imp * nz, clamp(-imp * 0.04, -0.6, 0.6));
                        self.stats.remote_ai_contacts += 1;
                    }
                }
            }
            if self.cfg.walls_from_trace { if let Some(fr) = fr_opt { for i in 1..=nai { self.adopt(i, fr, k); } } }
            self.rt.prev_upset = (0..nai).map(|i| { let (r, p) = (self.ai[i].car.roll, self.ai[i].car.pitch);
                (r.is_finite() && r.abs() > 45f64.to_radians()) || (p.is_finite() && p.abs() > 45f64.to_radians()) }).collect();
        }
        self.net_puppet();
        if !holding {
        let mut fin = match fr_opt {
            Some(fr) => self.rd.frame_in(fr, nai).expect("race record"),
            None => {
                let ps = if self.pad.is_some() { 0.0 } else { project(if self.from_data { &self.cline } else { &self.rc.line }, self.player.car.x, self.player.car.z, if self.from_data && self.frame == 0 { None } else { Some(self.race.s_prev) }).0 };
                racer_race::FrameIn { t: 0.0, v: 0.0, throttle: 0.0, t_top: 0.0, rst: false, ps, inbox: false, accel: false, grid: self.race.grid, events: Vec::new(), evmark: 0,
                    ai_lap: Vec::new(), ai_s: Vec::new(), lt_ai_lap: Vec::new(), lt_ai_s: Vec::new(), ai_v: Vec::new(), pit: None }
            }
        };
        fin.rst = fin.rst || std::mem::take(&mut self.rst_pending);
        self.rst_last = fin.rst;
        fin.t = self.player.car.t; fin.v = self.player.car.v; fin.throttle = input.throttle; fin.t_top = t_top;
        if self.from_data && k == 0 { fin.t_top = self.race.cfg.s0_t; }
        if fr_opt.is_none() {
            let own = self.ev_pending.iter().take_while(|e| matches!(e, Ev::Inc { car: 0, .. })).count();
            if self.from_data { let t = self.player.car.t; for h in self.pitx.flag_at.iter_mut() { if !h.2 && t >= h.0 { h.2 = true; self.ev_pending.push(Ev::RuleFlag { car: h.1 });
                if self.pitx.log { let l = format!("t {:.1} {} owes a drive-through (the test hook)", t, if h.1 == 0 { "you".to_string() } else { format!("AI {}", h.1) }); eprintln!("  [pit] {l}"); self.pitx.lines.push(l); } } } }
            fin.events = std::mem::take(&mut self.ev_pending); fin.evmark = own;
        }
        if let Some(s) = self.st.as_ref() {
            fin.ai_lap = s.cars.iter().map(|a| a.lap).collect(); fin.ai_s = s.cars.iter().map(|a| a.s).collect();
            fin.ai_v = self.ai.iter().map(|c| c.car.v).collect();
        }
        fin.lt_ai_lap = self.prev_ai.0.clone(); fin.lt_ai_s = self.prev_ai.1.clone();
        fin.accel = std::mem::take(&mut self.end_practice);
        if self.from_data && self.race.pits.is_some() {
            let (x, z, th) = { let c = &self.player.car; (c.x, c.z, c.theta) };
            self.refresh_stall();
            let mine = self.pitx.stall.as_ref().map(|st| (st.sd, st.sl));
            let inbox = if self.pad.is_some() { crate::skidpad::in_pit_box(x, z) } else { crate::pitrun::in_pit_box(self.rc.pit.as_ref(), &mut self.pitx.ph, x, z, &self.cline, mine) };
            let in_stall = self.pitx.stall.as_ref().map_or(inbox, |st| st.holds(x, z, th, self.pitx.car));
            fin.inbox = inbox;
            let tnow = self.player.car.t; let st_done = self.race.pits.as_ref().is_some_and(|p| p.p.st == 2);
            for h in self.pitx.dmg_at.iter().filter(|h| h.1 == 0) {
                if tnow >= h.0 && self.pre.damage[0] < h.2 && !st_done {
                    self.pre.damage[0] = h.2;
                    if self.pitx.log { let l = format!("t {:.1} you: damaged by the test hook ({})", tnow, h.2); eprintln!("  [pit] {l}"); self.pitx.lines.push(l); }
                }
            }
            let dmg = self.pre.damage.iter().sum::<f64>() + self.pre.engine;
            fin.pit = Some(racer_race::pit::PitIn { clock: self.st.as_ref().map_or(0.0, |s| s.clock),
                p: racer_race::pit::PlayerIn { ran: true, wrecked: self.wreck.active, inbox: Some(inbox), dmg, thr: input.throttle, x, z, th, in_stall, ..Default::default() }, ..Default::default() });
        }
        let (was_practice, best_before) = (self.race.phase == "practice", self.race.best_lap);
        let pending0 = self.race.inc.pending(0);
        self.race.step(&fin);
        if self.from_data && self.race.pits.is_some() {
            if let Some((pin, rest)) = self.race.pit_out.as_ref().map(|o| (o.pinned, o.restore)) {
                if pin { let h = self.race.pits.as_ref().map_or((0.0, 0.0, 0.0), |p| p.p.hold); self.player.car.place(h.0, h.1, h.2, 0.0); }
                let own = self.race.pits.as_ref().is_some_and(|p| p.own.is_some());
                if rest && own {
                    self.pre.damage = [0.0; 4]; self.pre.engine = 0.0;
                } else if rest {
                    self.pre.damage = [0.0; 4]; self.pre.engine = 0.0;
                    if let (Some(f), Some(bi)) = (self.fuel.as_mut(), self.burn_ix) { f.refill(); self.player.car.integ.p[bi] = 0.0; }
                    let mut t = racer_glue::tyre_temp::TyreTemp::new(Default::default());
                    for i in 0..4 { let mc = (0..3).map(|z| t.carc[i][z] / 3.0).sum::<f64>(); t.mu[i] = crate::tyre::grip_for(&t, mc, self.opts.wet as i32); }
                    self.tt = t;
                }
            }
            if let Some(o) = self.race.pits.as_ref().and_then(|p| p.own.as_ref()) {
                let st = self.race.pits.as_ref().map_or(0, |p| p.p.st);
                if st != self.pitx.you_st {
                    let t = self.player.car.t;
                    let l = match (st, o.stops.last()) {
                        (1, Some(s)) => format!("t {t:.2} you: stopped in your stall (stall_{}): repairing {:.1} s for damage {:.2}", self.pitx.stall.as_ref().map_or(-1, |x| x.k), s.secs, s.dmg),
                        (2, _) => format!("t {t:.2} you: repair done -- damage repaired (tyres and fuel as they were)"),
                        (0, Some(s)) if self.pitx.you_st == 1 && !s.done => { self.pitx.abort_t = t; format!("t {t:.2} you: drove off {:.1} s into the repair -- the damage stays", t - s.t0) }
                        _ => format!("t {t:.2} you: pit stop over"),
                    };
                    if self.pitx.log { eprintln!("  [pit] {l}"); }
                    self.pitx.lines.push(l); self.pitx.you_st = st;
                }
            }
            if self.pitx.log {
                let st = self.race.pits.as_ref().map_or(0, |p| p.p.st);
                if st != self.pitx.you_st {
                    let l = format!("t {:.2} you: pit stop {}{}", self.player.car.t, ["none", "service", "done"][st as usize],
                        if st == 2 { " (damage, tyres and fuel restored)" } else if st == 1 { " (in the box)" } else { "" });
                    eprintln!("  [pit] {l}"); self.pitx.lines.push(l); self.pitx.you_st = st;
                }
                let (pend, inb) = (self.race.inc.pending(0), fin.inbox);
                if pend != pending0 { let l = format!("t {:.1} you: black flag {}", self.player.car.t, if pend { "owed" } else { "served" }); eprintln!("  [pit] {l}"); self.pitx.lines.push(l); }
                if inb != self.pitx.bf_prev { let l = format!("t {:.1} you: {} the pit box stretch at {:.0} km/h", self.player.car.t, if inb { "entered" } else { "left" }, 3.6 * self.player.car.v); eprintln!("  [pit] {l}"); self.pitx.lines.push(l); self.pitx.bf_prev = inb; }
            }
        }
        if was_practice && self.race.phase == "race" && !self.grid_formed { self.form_grid(if best_before > 0.0 { best_before } else { f64::INFINITY }); self.net_grid_place(); fin.ai_lap = self.st.as_ref().map(|s| s.cars.iter().map(|a| a.lap).collect()).unwrap_or_default(); fin.ai_s = self.st.as_ref().map(|s| s.cars.iter().map(|a| a.s).collect()).unwrap_or_default(); }
        self.prev_ai = (fin.ai_lap.clone(), fin.ai_s.clone());
        }
        { let [_, _, cmz, cpk, _, _] = self.pre.last;
          if cpk > 1.0e3 { self.ffb_jolt = clamp(if cmz != 0.0 { racer_ai::jsign(cmz) } else { 1.0 } * (cpk / 4.0e4).min(1.0), -1.0, 1.0); } }
        if self.want_ffb { let obs = self.player.car.ffb_obs(); self.ffb_snap = Some(FfbSnap { obs, jolt: self.ffb_jolt }); }
        if let Some(h) = self.stall_hold { if !self.wreck.active { self.player.car.place(h.0, h.1, h.2, 0.0); } }
        self.export(input);
        self.net_export();
        if (self.race.go || holding) && !self.ai.is_empty() { self.player_contacts(fr_opt, (pwx, pwz)); }
        self.player_draft();
        self.remote_contacts((pwx, pwz));
        if holding { self.ev_pending.clear(); self.rst_pending = false; self.net_keepalive(); return &self.world; }
        self.net_send();
        self.stats.frames += 1; self.frame += 1;
        self.stats.ground_mismatch = self.cfg.ground.mismatches();
        &self.world
    }

    fn wreck_rule(&mut self, damaged_before: bool) {
        const WRECK_CLOSE: f64 = 12.0; const WRECK_MS: f64 = 50.0 / 3.6; const ABS_ONSET: f64 = 5.0;
        let [_, _, _, _, _chard, cclose] = self.pre.last; let chard = _chard; let bnd_pk = self.bnd[3];
        let (v, t) = (self.player.car.v, self.player.car.t);
        if std::env::var("RACER_SESSION_WBDBG").is_ok() && (6800..6830).contains(&self.frame) { eprintln!("      [rule] k={} cclose {:.3} chard {:.1} v {:.2} t {:.4} abs ep {:.3} sum {:.3} n {} at {:.4}; damaged_before {damaged_before}", self.frame, cclose, chard, v, t, self.wreck.abs_ep, self.wreck.abs_sum, self.wreck.abs_n, self.wreck.abs_t); }
        let w = &mut self.wreck;
        if (cclose > WRECK_CLOSE || bnd_pk > 1.0e3) && v.abs() > WRECK_MS { w.active = true; return; }
        if !damaged_before { w.abs_sum = 0.0; w.abs_n = 0; }
        if cclose > ABS_ONSET && chard > 1.0e3 { w.abs_ep = w.abs_ep.max(cclose); w.abs_t = t; }
        else if w.abs_ep > 0.0 && (cclose < 1.0 || t - w.abs_t > 0.3) {
            w.abs_sum += w.abs_ep * w.abs_ep; w.abs_n += 1; w.abs_ep = 0.0;
            if w.abs_n >= 2 && w.abs_sum >= WRECK_CLOSE * WRECK_CLOSE { w.active = true; }
        }
    }

    fn wreck_frame(&mut self, input: &Input, dt: f64, fr: Option<&Frame>) {
        use racer_glue::wreck::{Body, Geometry, V3};
        let gdt = if dt > 1e-4 { dt } else { 1.0 / 60.0 };
        if self.wreck.body.is_none() {
            let m = self.mass_ix.map_or(617.0, |i| self.player.car.integ.p[i]);
            let (wvx, wvz) = self.player.world_velocity();
            let st = self.player.case.states;
            let g = |ix: Option<usize>| ix.map_or(0.0, |i| self.player.car.integ.u[i]);
            let (pp, q, w, r) = (g(st.pp), g(st.q), g(st.w), g(st.r));
            let c = &self.player.car;
            let mut b = Body::new(Geometry::new(m));
            let on = self.wreck.off.map(|o| !o);
            racer_glue::wreck::start(&mut b, c.x, c.z, c.y, c.theta, c.pitch, 0.0 + c.roll, [wvx, w, -wvz] as V3, [pp, r, q] as V3, None, on, [self.pre.damage_mu(0), self.pre.damage_mu(1), self.pre.damage_mu(2), self.pre.damage_mu(3)]);
            self.wreck.plane = racer_glue::wreck::Plane { x0: c.x, z0: -c.z, h0: c.y, gx: 0.0, gz: 0.0 };
            self.wreck.wv = (wvx, wvz);
            self.wreck.body = Some(b);
        }
        let dm = [self.pre.damage_mu(0), self.pre.damage_mu(1), self.pre.damage_mu(2), self.pre.damage_mu(3)];
        let on = self.wreck.off.map(|o| !o);
        if let Some(b) = self.wreck.body.as_mut() { b.dmu = dm; b.on = on; }
        let (x0, z0, th0) = (self.player.car.x, self.player.car.z, self.player.car.theta);
        self.wreck.theta = self.player.car.theta;
        if let (Some(f), Some(b), true) = (fr, self.wreck.body.as_ref(), std::env::var("RACER_SESSION_WBDBG").is_ok()) {
            let tv: Vec<f64> = (1..=18).map(|j| f.get(&format!("gl.wb.0_{j}")).unwrap_or(f64::NAN)).collect();
            let mine: Vec<f64> = b.p.iter().chain(b.v.iter()).chain(b.r.iter().flatten()).chain(b.w.iter()).copied().collect();
            let d: f64 = mine.iter().zip(&tv).map(|(a, c)| if a.is_nan() && c.is_nan() { 0.0 } else { (a - c).abs() }).fold(0.0, f64::max);
            eprintln!("      [wb] frame {} body before step: max |mine - trace| = {d:e}; p {:?} / {:?}; v {:?} / {:?}; w {:?} / {:?}; nwb {:?}", self.frame, &mine[0..3], &tv[0..3], &mine[3..6], &tv[3..6], &mine[15..18], &tv[15..18], f.get("gl.nwb"));
        }
        if let Some(w) = self.cfg.ground.wreck_step(&mut self.wreck, input.brake, dt) {
            if let Some(b) = self.wreck.body.as_mut() {
                let v = (b.v[0] * b.v[0] + b.v[1] * b.v[1] + b.v[2] * b.v[2]).sqrt();
                let mut gone: Vec<(usize, &str)> = Vec::new();
                if b.wall_peak > 3.0e4 && v > 3.0 {
                    for i in crate::wheeloff::wall_tears(x0, z0, th0, v, b.wall_n[0], -b.wall_n[2], &self.wreck.off) {
                        self.wreck.loose.push(crate::wheeloff::off_wall(x0, z0, th0, v, b.wall_n[0], -b.wall_n[2], i));
                        self.wreck.off[i] = true; b.on[i] = false; gone.push((i, "on the wall"));
                    }
                }
                let (tv, tf) = crate::wheeloff::wheel_tear();
                for i in racer_glue::wreck::ground_tears(b, tv, tf * b.g.m * 9.80665) {
                    let rh = [b.g.wheel_x[i], b.g.wheel_r[i] - b.g.hcg, b.g.wheel_z[i]];
                    let o = racer_glue::wreck::mv(&b.r, rh);
                    let hub = [b.p[0] + o[0], b.p[1] + o[1], b.p[2] + o[2]];
                    self.wreck.loose.push(crate::wheeloff::Loose { p: [hub[0], hub[1], -hub[2]], v: [b.v[0], b.v[1].max(0.0) + 2.0, -b.v[2]], spin: 0.0, rate: b.spin[i], corner: i });
                    self.wreck.off[i] = true; b.on[i] = false; gone.push((i, "on the ground"));
                }
                for (i, how) in gone { eprintln!("racer: [WRECK] {} torn off {how} at {:.0} km/h", crate::wheeloff::NAMES[i], v * 3.6); }
            }
            let c = &mut self.player.car;
            c.x = w.x; c.z = w.z; c.y = w.y; c.theta = w.theta; c.v = w.v; c.pitch = w.pitch; c.roll = w.roll;
            c.toff += gdt; c.t = c.integ.t + c.toff;
        }
    }

    fn player_draft(&mut self) {
        let c = &self.player.car;
        if self.cfg.ground.on_road(c.x, c.z, c.theta) == Some(false) { return; }
        let leads: Vec<(f64, f64, f64, f64)> = self.ai.iter().enumerate().map(|(k, a)| (a.car.x, a.car.z, a.car.theta, self.st.as_ref().map_or(a.car.v, |s| s.cars[k].v))).collect();
        let tw = draft_tow(c.x, c.z, c.theta, c.v, &leads, DRAFT_LEN);
        if tw > 0.0 { self.pre.cda = 1.0 - DRAFT_DRAG_CUT * clamp(tw / TOW_MAX, 0.0, 1.0); } else { self.pre.cda = 1.0; }
    }

    pub fn gear(&self) -> i64 { self.player.car.gear }
    pub fn rpm(&self) -> f64 { self.player.car.rpm }
    pub fn ngears(&self) -> i64 { self.player.car.set.ngears() }
    pub fn rpm_in_gear(&self, g: i64) -> f64 {
        let c = &self.player.car; let st = &c.set;
        c.v.abs() / st.rw_r * st.gearratio(g) * st.final_ * 60.0 / (2.0 * std::f64::consts::PI)
    }

    fn player_contacts(&mut self, fr: Option<&Frame>, pv: (f64, f64)) {
        const AM: f64 = 560.0;
        if self.net_watching() { return; }
        let (px, pz, pth) = (self.player.car.x, self.player.car.z, self.player.car.theta);
        for k in 0..self.ai.len() {
            let (qx, qz, qth) = match fr {
                Some(f) => match (f.get(&format!("pose{}.x", k + 1)), f.get(&format!("pose{}.z", k + 1)), f.get(&format!("pose{}.yaw", k + 1))) {
                    (Some(x), Some(z), Some(t)) => (x, z, t), _ => continue },
                None => { let c = &self.ai[k].car; (c.x, c.z, c.theta) }
            };
            let (dx, dz) = (qx - px, qz - pz); let d = hypot(dx, dz);
            if d < 1e-3 || d > 3.8 + 0.8 { continue; }
            let (nx, nz) = (dx / d, dz / d);
            let av = self.st.as_ref().map_or(self.ai[k].car.v, |s| s.cars[k].v);
            let (avx, avz) = (av * cos(qth), av * sin(qth));
            let yaw = self.player.yaw();
            let Some(imp) = racer_glue::contact::car_contact_impulse(px, pz, pth, pv.0, pv.1, yaw, qx, qz, avx, avz, qth, 0.0, false) else { continue };
            if self.cfg.sw.wreck && self.wreck.active {
                if let Some(b) = self.wreck.body.as_mut() { racer_glue::wreck::wrecked_bump(b, imp[0], imp[1], imp[2], imp[4]); }
            } else { self.player.bump6(imp[0], imp[1], imp[2], imp[4], imp[5], imp[6]); }
            if !(self.cfg.sw.wreck && self.wreck.active) {
                let closing = imp[3] / ((1.0 + racer_glue::contact::CAR_E) * racer_glue::contact::CAR_M / 2.0);
                if closing > 0.0 {
                    let th = self.player.car.theta;
                    self.pre.impact(imp[0] * cos(th) + imp[1] * sin(th), -imp[0] * sin(th) + imp[1] * cos(th), closing);
                }
            }
            {
                let pdv = hypot(imp[0], imp[1]);
                if pdv > ABS_ONSET / 2.0 && !self.start_holding() {
                    if let Some(s) = self.st.as_ref() {
                        let (lc, clk, el) = (ledger_cfg(&self.rc), s.clock, limp_elig(&self.rc, s, k + 1));
                        self.ledger.dmg_add(&lc, clk, k as i64 + 1, 0, pdv * pdv, el);
                    }
                }
            }
            let j = imp[3];
            { let lat = -dx * sin(pth) + dz * cos(pth); self.ffb_jolt = clamp(-racer_ai::jsign(lat) * 0.6, -1.0, 1.0); self.ffb_jolt = clamp(self.ffb_jolt - racer_ai::jsign(lat) * (j / 560.0) * 0.4 - 0.5, -1.0, 1.0); }
            if self.start_holding() { self.stats.player_contacts += 1; continue; }
            let alat = -dx * sin(qth) + dz * cos(qth);
            self.ai[k].bump((j / AM) * nx, (j / AM) * nz, clamp(racer_ai::jsign(alat) * (j / AM) * 0.05, -1.0, 1.0));
            self.stats.player_contacts += 1;
        }
    }

    fn adopt(&mut self, i: usize, fr: &Frame, k: usize) {
        let pre = if i == 0 { "you".to_string() } else { format!("aiphys{i}") };
        let ix = match self.ix.as_ref() { Some(x) => x.clone(), None => return };
        let c = if i == 0 { &mut self.player } else { &mut self.ai[i - 1] };
        let n = c.car.integ.u.len();
        let mut tu = Vec::with_capacity(n);
        for j in 1..=n { match ix.m.get(&format!("{pre}.u_{j}")) { Some(&q) => tu.push(fr.vals[q]), None => return } }
        let g = |nm: &str| ix.m.get(&format!("{pre}.{nm}")).map(|&q| fr.vals[q]);
        let k_ = &c.car;
        let mut mine: Vec<(&str, f64)> = vec![("gear", k_.gear as f64), ("zref", k_.zref), ("zr_prev_1", k_.zr_prev[0]), ("zr_prev_2", k_.zr_prev[1]), ("zr_prev_3", k_.zr_prev[2]),
            ("zr_prev_4", k_.zr_prev[3]), ("x", k_.x), ("y", k_.y), ("z", k_.z), ("θ", k_.theta), ("v", k_.v), ("t", k_.t), ("rpm", k_.rpm), ("gear_n", k_.gear_n as f64),
            ("pitch", k_.pitch), ("roll", k_.roll), ("vacc", k_.vacc), ("heave", k_.heave), ("rh_1", k_.rh[0]), ("rh_2", k_.rh[1]), ("rh_3", k_.rh[2]), ("rh_4", k_.rh[3]),
            ("grounded", k_.grounded as i32 as f64), ("toff", k_.toff), ("vref", k_.vref), ("vref_set", k_.vref_set as i32 as f64), ("gsl_1", k_.gsl[0]), ("gsl_2", k_.gsl[1]), ("gsl_set", k_.gsl_set as i32 as f64)];
        let u_same = tu.iter().zip(&c.car.integ.u).all(|(a, b)| same(*a, *b));
        let f_same = mine.iter().all(|(nm, v)| g(nm).map_or(true, |t| same(t, *v)));
        if u_same && f_same { return; }
        let jump = match (g("x"), g("z")) { (Some(x), Some(z)) => hypot(x - c.car.x, z - c.car.z), _ => 0.0 };
        c.car.integ.u.copy_from_slice(&tu); c.car.integ.u_modified();
        let t = |nm: &str| g(nm).unwrap_or(f64::NAN);
        let kk = &mut c.car;
        kk.gear = t("gear") as i64; kk.zref = t("zref"); kk.zr_prev = [t("zr_prev_1"), t("zr_prev_2"), t("zr_prev_3"), t("zr_prev_4")];
        kk.x = t("x"); kk.y = t("y"); kk.z = t("z"); kk.theta = t("θ"); kk.v = t("v"); kk.t = t("t"); kk.rpm = t("rpm"); kk.gear_n = t("gear_n") as i64;
        kk.pitch = t("pitch"); kk.roll = t("roll"); kk.vacc = t("vacc"); kk.heave = t("heave"); kk.rh = [t("rh_1"), t("rh_2"), t("rh_3"), t("rh_4")];
        kk.grounded = t("grounded") != 0.0; kk.toff = t("toff"); kk.vref = t("vref"); kk.vref_set = t("vref_set") != 0.0; kk.gsl = [t("gsl_1"), t("gsl_2")]; kk.gsl_set = t("gsl_set") != 0.0;
        mine.clear();
        if i == 0 && jump > 1.0 { let z = self.player.car.zref; self.cfg.ground.resync_player(z); }
        if self.stats.wall_adopted.len() <= i { self.stats.wall_adopted.resize(i + 1, 0); self.stats.wall_first.resize(i + 1, None); }
        self.stats.wall_adopted[i] += 1; if self.stats.wall_first[i].is_none() { self.stats.wall_first[i] = Some(k); }
    }

    fn export(&mut self, input: &Input) {
        let w = &mut self.world;
        w.session.t = self.player.car.t; w.session.go = self.race.go; w.session.done = self.race.done; w.session.phase = self.race.phase.clone();
        w.you = wcar(&self.player, &w.you); w.you.laps = self.race.laps;
        w.you_u = self.player.car.integ.u.clone();
        w.input = input.clone();
        {
            let c = &self.race.cfg;
            let mut ex = self.race.flatten();
            ex.push(("rc.cfg.nai".into(), c.nai as f64)); ex.push(("rc.cfg.is_race".into(), c.is_race as i32 as f64));
            ex.push(("rc.cfg.laps_r".into(), c.laps_r as f64)); ex.push(("rc.cfg.cl_total".into(), c.cl_total));
            if let Some(sl) = &self.start_lights {
                let cd = match sl.green_at { None if sl.armed && sl.held_t > 0.0 => (START_COUNTDOWN - sl.held_t).max(1e-6), None => -1.0, Some(t0) => if self.player.car.t - t0 < START_GO_SHOW { 0.0 } else { -1.0 } };
                if let Some(e) = ex.iter_mut().find(|e| e.0 == "rc.cd_left") { e.1 = cd; } else { ex.push(("rc.cd_left".into(), cd)); }
                if sl.green_at.is_none() && !sl.armed { ex.push(("rc.start_prompt".into(), sl.prompt_t)); }
            }
            w.extra = ex;
        }
        w.lap.last = self.race.last_lap; w.lap.best = self.race.best_lap; w.lap.t0 = self.race.lap_t0; w.lap.finpos = self.race.finpos;
        for (k, c) in self.ai.iter().enumerate() {
            if k < w.ai_phys.len() { w.ai_phys[k] = wcar(c, &w.ai_phys[k]); w.ai_u[k] = c.car.integ.u.clone(); }
        }
        if let Some(s) = self.st.as_ref() {
            for (k, a) in s.cars.iter().enumerate() { if k < w.ai.len() { let o = &w.ai[k];
                w.ai[k] = AiCar { s: a.s, v: a.v, lap: a.lap, lane: a.lane, tlane: a.tlane, spin: o.spin, follow: a.follow, pace: a.pace, mishap: a.mishap, vlane: o.vlane }; } }
        }
        for (k, c) in self.ai.iter().enumerate() {
            if k < w.poses.len() { let q = &c.car;
                w.poses[k] = Pose { x: q.x, y: q.y, z: q.z, yaw: q.theta, pitch: if q.pitch.is_finite() { q.pitch } else { 0.0 }, roll: q.roll }; }
        }
        self.export_view(input);
    }

    pub fn wheel_slips(&self, k: usize) -> Option<([f64; 4], [f64; 4])> { self.slide.get(k).map(|s| (s.kap, s.alp)) }

    fn export_view(&mut self, input: &Input) {
        let (rwf, rw_r, ms) = (self.rc.k.rwf, self.rc.k.rw_r, self.rc.ctl.pp_maxsteer);
        let t = self.player.car.t;
        if self.slide.len() != self.ai.len() + 1 { self.slide = vec![Default::default(); self.ai.len() + 1]; self.ai_steer.resize(self.ai.len(), 0.0); }
        if self.wreck.active { self.slide[0].off(); }
        else { let c = &self.player.car; self.slide[0].step(self.player.telemetry(), (c.x, c.z, c.theta), input.steer, rwf, rw_r, ms, t); }
        for k in 0..self.ai.len() {
            let c = &self.ai[k]; let gone = self.st.as_ref().map_or(false, |s| s.flags.get(k).map_or(false, |f| f.gone));
            if gone { self.slide[k + 1].off(); } else { self.slide[k + 1].step(c.telemetry(), (c.car.x, c.car.z, c.car.theta), self.ai_steer[k], rwf, rw_r, ms, t); }
        }
        let ring: [[f64; 3]; 4] = match &self.x55 {
            Some(x) if x.stepped => std::array::from_fn(|i| x.tyres[i].ring_rgb()),
            _ => std::array::from_fn(|i| { let c = crate::tyre::tt_colour((self.tt.surf[i][0] + self.tt.surf[i][1] + self.tt.surf[i][2]) / 3.0); [c.0, c.1, c.2] }),
        };
        let tyre: [i8; 4] = match &self.x55 {
            Some(x) if x.stepped => std::array::from_fn(|i| x.tyres[i].state()),
            _ => std::array::from_fn(|i| crate::tyre::tt_state(&self.tt, i)),
        };
        let tc = self.player.car.tc;
        let raw = if self.wreck.active { None } else {
            let c = &self.player.car;
            c.fz_static().and_then(|z0| {
                let mut k = [0.0; 4];
                for i in 0..4 {
                    let (p, p0) = match &self.x55 { Some(x) if x.stepped => (x.tyres[i].phot, x.tyres[i].p_opt), _ => (1.0, 1.0) };
                    k[i] = crate::tyre::patch_area_k(c.fz[i], z0[i], p, p0)?;
                }
                Some(k)
            })
        };
        let patch_k = self.patch_f.step(raw, t);
        if self.pad.is_some() { self.map_line = None; }
        else if self.map_line.as_ref().map_or(true, |m| m.0 .3 != self.cline.total || m.0 .0.len() != self.cline.x.len()) {
            let l = &self.cline; self.map_line = Some(racer_sim::world::MapLine(std::sync::Arc::new((l.x.clone(), l.z.clone(), l.s.clone(), l.total))));
        }
        let w = &mut self.world;
        w.view.tc = tc; w.view.ring = ring; w.view.tyre = Some(tyre); w.view.line = self.map_line.clone();
        w.view.patch_k = patch_k;
        w.view.patch = Some(self.x55.as_ref().map_or_else(|| racer_build::xply::patch(racer_build::xply::lotus()), |x| x.patch));
        w.view.drums = self.x55.as_ref().and_then(|x| x.drums());
        w.view.engine_c = self.eng.as_ref().map(|e| (e.water(), e.oil()));
        w.view.pad = self.pad.is_some();
        if self.from_data { w.wrecked = self.wreck.active; }
        w.view.slide = self.slide.iter().map(|s| s.q).collect();
        w.view.ratio = self.slide.iter().map(|s| s.ratio).collect();
        w.view.damage = self.pre.damage.iter().sum::<f64>() + self.pre.engine;
        w.view.wheels_off = self.wreck.off;
        w.view.loose_wheels = self.wreck.loose.iter().map(|l| (l.corner, l.p, l.spin)).collect();
        match self.race.pits.as_ref() {
            Some(p) => { w.view.pit_state = p.p.st; w.view.meatball_until = p.p.meatball_t; w.view.meatball = t < p.p.meatball_t;
                         w.view.pit_t0 = p.p.t0; w.view.pit_secs = p.own.as_ref().map_or(p.cfg.pit_secs, |o| o.secs); w.view.pit_flow = true; }
            None => { w.view.pit_state = 0; w.view.meatball_until = f64::NEG_INFINITY; w.view.meatball = false; w.view.pit_t0 = f64::NEG_INFINITY; w.view.pit_secs = 0.0; w.view.pit_flow = false; }
        }
        let pm = pitin_mode();
        let called = self.race.inc.pending(0) || w.view.meatball || (self.race.done && self.player.car.v > 0.5);
        let (marks, own, hint, abort_t) = self.pit_marks();
        let w = &mut self.world;
        if w.view.stalls != marks { w.view.stalls = marks; }
        w.view.pit_own = own; w.view.pit_hint = hint; w.view.pit_abort_t = abort_t;
        let mine = w.view.stalls.iter().find(|m| m.mine).cloned();
        w.view.pitin = if pm == 0 || !(called || pm == 2) { None } else if let Some(m) = mine {
            let (x, z) = m.sign_board();
            let near = racer_ai::hypot(x - self.player.car.x, z - self.player.car.z) < 40.0 && pm != 2;
            (!near).then(|| [x, self.cfg.ground.loose_z(x, z) + racer_sim::world::StallMark::SIGN_LOW, z])
        } else {
            let g = &self.cfg.ground;
            self.rc.pit.as_ref().and_then(|pf| pf.stall_at(0).map(|(sd, sl)| pf.tworld(sd + 3.0, sl))).map(|(x, z, _)| [x, g.loose_z(x, z) + 1.6, z])
        };
    }
}

impl Session {
    fn pit_marks(&mut self) -> (Vec<racer_sim::world::StallMark>, bool, bool, f64) {
        let own = self.race.pits.as_ref().is_some_and(|p| p.own.is_some());
        let Some(pf) = self.rc.pit.as_ref().filter(|_| own) else { return (Vec::new(), false, false, f64::NEG_INFINITY) };
        let (nai, me, car) = (self.ai.len(), self.my_car_id(), self.pitx.car);
        let humans = self.net.as_ref().map_or(1, |n| n.humans());
        let who: Vec<(u8, String, String)> = (1..=humans as u8).map(|id| match self.net.as_ref() {
            Some(n) => (id, n.name_of(id), n.colour_of(id).unwrap_or_default()),
            None => (id, String::new(), String::new()),
        }).collect();
        let key = format!("{me} {nai} {car:?} {who:?}");
        if key != self.pitx.marks_key {
            let g = &self.cfg.ground;
            self.pitx.marks = who.iter().filter_map(|(id, name, colour)| {
                let st = crate::pitbox::human_stall(pf, nai, *id, car)?;
                Some(racer_sim::world::StallMark { id: *id, mine: *id == me, c: [st.x, g.loose_z(st.x, st.z), st.z], fwd: [st.fwd.0, st.fwd.1], side: [st.side.0, st.side.1],
                    len: st.len, wid: st.wid, name: name.clone(), colour: colour.clone() })
            }).collect();
            self.pitx.marks_key = key;
            let l = format!("pit stalls: {}", self.pitx.marks.iter().map(|m| format!("car {}{} at ({:.1}, {:.1})", m.id, if m.mine { " (you)" } else { "" }, m.c[0], m.c[2])).collect::<Vec<_>>().join(", "));
            if self.pitx.log { eprintln!("  [pit] {l}"); }
            self.pitx.lines.push(l);
        }
        let p = self.race.pits.as_ref().unwrap();
        let dmg = self.pre.damage.iter().sum::<f64>() + self.pre.engine;
        let hint = dmg >= p.cfg.meatball_min && p.p.st == 0 && !self.wreck.active && self.pitx.stall.as_ref().is_some_and(|st| {
            let c = &self.player.car;
            let (sg, d, _) = pf.tlocate(c.x, c.z, self.pitx.ph);
            let a = pf.pit_in - 150.0;
            let (u, us) = (racer_ai::jmod(sg - a, pf.tlap), racer_ai::jmod(st.sd - a, pf.tlap));
            pf.pit_in.is_finite() && u <= us + 3.0 && (!pf.has_pit_line() || (d - pf.pit_dlat_raw(sg)).abs() < 6.0 || st.contains(c.x, c.z))
        });
        (self.pitx.marks.clone(), true, hint, self.pitx.abort_t)
    }

    pub fn pit_report(&self) -> String {
        let Some(o) = self.race.pits.as_ref().and_then(|p| p.own.as_ref()) else { return String::new() };
        if o.stops.is_empty() { return String::new(); }
        let mut t = String::from("[pit stops]\n");
        for (i, s) in o.stops.iter().enumerate() {
            let how = if s.done { format!("damage {:.2} repaired in {:.1} s", s.dmg, s.secs) } else if s.end.is_finite() { format!("drove off after {:.1} s of {:.1} s -- damage {:.2} kept", s.end - s.t0, s.secs, s.dmg) } else { format!("repair under way ({:.1} s, damage {:.2})", s.secs, s.dmg) };
            t += &format!("pit_stop_{}\tt {:.1} s\tlap {}\t{}\n", i + 1, s.t0, s.lap + 1, how);
        }
        t
    }
}

pub fn pitin_mode() -> u8 {
    static M: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *M.get_or_init(|| match std::env::var("JM_PITIN").as_deref() { Ok("0") => 0, Ok("force") => 2, _ => 1 })
}

pub fn recover_meatball_julia() -> bool { std::env::var("RACER_RECOVER_MEATBALL").is_ok_and(|v| v == "julia") }

pub const NET_SLOTS: usize = 9;
const HIDDEN: Pose = Pose { x: 0.0, y: -5000.0, z: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };

pub fn net_variant_pose(nai: usize, set: usize, id: u8, v: usize) -> usize { nai + NET_SLOTS + (id as usize - 1) * set + v }

impl Session {
    pub fn enable_net(&mut self, opts: crate::netrace::NetOpts) -> Result<(), String> {
        let n = crate::netrace::NetRace::open(opts)?;
        self.net_attach(n);
        Ok(())
    }

    fn net_attach(&mut self, mut n: crate::netrace::NetRace) {
        n.s_pole = project(&self.rc.line, self.player.car.x, self.player.car.z, None).0;
        if !n.ishost { self.race.cfg.practice_sec = f64::INFINITY; }
        self.net = Some(n);
    }

    pub fn set_start_lights(&mut self, need_arm: bool) {
        if self.frame > 0 || self.race.phase != "race" { return; }
        self.start_lights = Some(StartLights { need_arm, armed: !need_arm, ..Default::default() });
    }
    pub fn start_arm(&mut self) {
        if let Some(sl) = self.start_lights.as_mut() { if !sl.armed && sl.green_at.is_none() { sl.armed = true; sl.arm_press = true; eprintln!("racer: start lights: the countdown starts"); } }
    }
    pub fn start_holding(&self) -> bool { self.start_lights.as_ref().is_some_and(|s| s.green_at.is_none()) }
    fn start_hold(&mut self) -> bool {
        let dt = if self.cfg.dt > 1e-4 { self.cfg.dt } else { 1.0 / 60.0 };
        let t = self.player.car.t;
        if self.frame == 0 { return false; }
        let Some(sl) = self.start_lights.as_mut() else { return false };
        if sl.green_at.is_some() { return false; }
        if !sl.armed { sl.prompt_t += dt; return true; }
        sl.held_t += dt;
        if sl.held_t + 1e-9 < START_COUNTDOWN { return true; }
        sl.green_at = Some(t);
        eprintln!("racer: start lights: green");
        false
    }
    pub fn start_held_secs(&self) -> f64 { self.start_lights.as_ref().map_or(0.0, |s| s.prompt_t + s.held_t) }
    fn net_keepalive(&mut self) {
        let pose = { let c = &self.player.car; [c.x, c.y, c.z, c.theta, 0.0, 0.0] };
        let t = self.player.car.t;
        let host = { let Some(n) = self.net.as_mut() else { return };
            let now = n.link.now();
            if now - n.idle_send < 1.0 / n.opts.hz { return; }
            n.idle_send = now; n.send_own(t, pose); n.ishost };
        if host { self.net_send_field(t); }
    }

    pub fn take_net_from(&mut self, old: &mut Session) {
        let Some(mut n) = old.net.take() else { return };
        n.reset_race();
        if n.ishost { n.round += 1; } else { n.round = n.link.state.round; n.link.set_ready_gen(n.round); }
        println!("  netplay: race {} of this network race", n.round + 1);
        self.net_attach(n);
    }

    fn net_grid_place(&mut self) {
        let Some(n) = self.net.as_ref() else { return };
        if n.ishost { return; }
        let id = n.link.myid_or(2) as f64;
        let total = self.rc.line.total;
        let sp = project(&self.rc.line, self.spawn.0, self.spawn.1, None).0;
        let s = (sp - 9.0 * (self.ai.len() as f64 + id - 1.0)).rem_euclid(total);
        self.recover_at(s);
        println!("  netplay: the grid: car {id} starts behind the field");
    }

    pub fn net_restart_due(&self) -> bool {
        self.net.as_ref().is_some_and(|n| !n.ishost && n.adopted && n.link.heard_state && !n.link.state.end && n.link.state.round != n.round)
    }

    pub fn net_skip_round(&mut self) { if let Some(n) = self.net.as_mut() { n.round = n.link.state.round; } }

    pub fn net_may_restart(&self) -> bool { self.net.as_ref().is_none_or(|n| n.ishost) }

    pub fn net_may_pause(&self) -> bool { self.net_may_restart() }

    pub fn net_practice_end(&self, key: bool) -> bool {
        match self.net.as_ref() {
            Some(n) if !n.ishost => n.link.heard_state && n.link.state.race && self.race.phase == "practice",
            _ => key,
        }
    }

    pub fn net_host_left_for(&self) -> Option<f64> { self.net.as_ref().and_then(|n| n.host_end_t.map(|t| n.link.now() - t)) }

    pub fn net_idle(&mut self, paused: bool) {
        let race = self.race.phase == "race";
        let pose = { let c = &self.player.car; [c.x, c.y, c.z, c.theta, 0.0, 0.0] };
        let t = self.player.car.t;
        let Some(n) = self.net.as_mut() else { return };
        n.poll();
        if n.ishost { n.link.set_state(racer_net::HostState { round: n.round, go: n.started, pause: paused, race, end: false }); }
        let now = n.link.now();
        if now - n.idle_send >= 1.0 / n.opts.hz { n.idle_send = now; n.send_own(t, pose); }
    }

    fn net_place(&mut self) {
        let Some(n) = self.net.as_mut() else { return };
        if n.ishost || n.link.myid == 0 || self.player.car.t >= 5.0 { return; }
        let want = 9.0 * (n.link.myid_or(2) as f64 - 1.0);
        if (want - n.placed_back).abs() <= 1e-9 { return; }
        let by = want - n.placed_back;
        n.placed_back = want;
        let id = n.link.myid_or(2);
        if self.stall_hold.is_some() {
            let k = self.rc.pit.as_ref().map(|pf| crate::pitbox::human_stall_k(pf, self.ai.len(), id));
            if let Some(k) = k { if self.stall_start_at(k) { println!("  netplay: car {id} starts in its own stall (stall_{k})"); return; } }
            self.stall_hold = None;
        }
        let (cx, cz) = (self.player.car.x, self.player.car.z);
        let sr = project(&self.rc.line, cx, cz, None).0;
        let total = self.rc.line.total;
        self.recover_at((sr - by).rem_euclid(total));
        println!("  netplay: car {id} starts {want:.0} m behind the host's grid slot");
    }

    fn net_receive(&mut self) {
        self.net_place();
        let Some(mut n) = self.net.take() else { return };
        let line = self.rc.line.clone();
        let total = self.race.cfg.cl_total;
        let laps_r = self.race.cfg.laps_r;
        let frame = self.frame;
        let g = &mut self.cfg.ground;
        g.begin(frame, 1);
        let mut gz = |x: f64, z: f64| g.z(x, z);
        n.receive(&mut gz, &|x, z, h| project(&line, x, z, h), total, laps_r);
        self.net = Some(n);
    }

    fn net_hold(&mut self) -> bool {
        let pose = { let c = &self.player.car; [c.x, c.y, c.z, c.theta, 0.0, 0.0] };
        let (t, race) = (self.player.car.t, self.race.phase == "race");
        let Some(n) = self.net.as_mut() else { return false };
        let now = n.link.now();
        let text: Option<String> = if n.ishost {
            if !n.started {
                let first = n.round == 0;
                let live: usize = n.link.rxtime.iter().filter(|(id, t)| **id < racer_net::AI_ID0 && now - **t < 10.0).count();
                let booked = if first { n.link.book.as_ref().map_or(0, |b| b.given.len()) } else { 0 };
                let booked = n.link.last_id().map_or(booked, |l| booked.min(l as usize - 1));
                let want = booked.max(live);
                let ready = n.link.ready_for(n.round).len();
                let waited = now - *n.held_since.get_or_insert(now);
                if ready >= want || waited >= crate::netrace::start_wait_s(first) {
                    n.started = true;
                    let l = format!("  netplay: the race starts ({ready} of {want} joiners ready after {waited:.1} s)");
                    println!("{l}"); n.log.push(l);
                }
                n.link.set_state(racer_net::HostState { round: n.round, go: n.started, pause: false, race, end: false });
                (!n.started).then(|| crate::netrace::host_wait_text(ready, want))
            } else {
                n.link.set_state(racer_net::HostState { round: n.round, go: true, pause: false, race, end: false });
                None
            }
        } else {
            let st = n.link.state.clone();
            if n.link.heard_state && !n.adopted { n.adopted = true; n.round = st.round; }
            if n.adopted { n.link.set_ready_gen(n.round); }
            if st.end && n.link.heard_state {
                if n.host_end_t.is_none() { n.host_end_t = Some(now); println!("  netplay: {}", crate::netrace::HOST_LEFT_TEXT); }
                Some(crate::netrace::HOST_LEFT_TEXT.to_string())
            } else if (n.link.myid == 0 && !n.link.watching) || !n.link.heard_state {
                let waited = now - *n.held_since.get_or_insert(now);
                if waited >= crate::netrace::JOIN_WAIT_S && (n.link.myid == 0 && !n.link.watching || n.link.watching && !n.link.heard_state) { n.join_timeout = true; }
                Some(if n.join_timeout { crate::netrace::NO_HOST_TEXT } else { crate::netrace::WAIT_TEXT }.to_string())
            } else if st.round != n.round {
                Some(crate::netrace::HOST_RESTART_TEXT.to_string())
            } else if !st.go {
                Some(crate::netrace::START_WAIT_TEXT.to_string())
            } else if st.pause {
                Some(crate::netrace::HOST_PAUSED_TEXT.to_string())
            } else {
                if !n.started { n.started = true; }
                None
            }
        };
        if let Some(text) = text {
            let waited = now - *n.held_since.get_or_insert(now);
            if n.send_due(waited) {
                n.send_own(t, pose);
                if n.ishost { self.world.view.net_wait = Some(text); self.net_send_field(t); return true; }
            }
            self.world.view.net_wait = Some(text);
            return true;
        }
        let released = n.held_since.take().is_some();
        if released { n.last_send = -1.0; }
        self.world.view.net_wait = None;
        if released { self.net_place(); }
        false
    }

    pub fn net_watching(&self) -> bool { self.net.as_ref().is_some_and(|n| n.link.watching) }

    pub fn net_join_timeout(&self) -> bool { self.net.as_ref().map_or(false, |n| n.join_timeout) }

    pub fn net_held(&self) -> bool { self.net.as_ref().map_or(false, |n| n.held_since.is_some()) }

    fn net_puppet(&mut self) {
        let Some(n) = &self.net else { return };
        if n.ishost { return; }
        for d in n.drawn.iter().filter(|d| d.id >= racer_net::AI_ID0) {
            let i = (d.id - racer_net::AI_ID0) as usize;
            if let Some(c) = self.ai.get_mut(i) { c.car.x = d.x; c.car.z = d.z; c.car.theta = d.yaw; c.car.v = d.v; c.car.y = d.y; c.car.pitch = d.pitch; c.car.roll = d.roll; }
        }
        let laps: Vec<(usize, i64)> = n.ai_tracks.iter().map(|(id, t)| ((*id - racer_net::AI_ID0) as usize, t.laps)).collect();
        if let Some(st) = self.st.as_mut() { for (i, l) in laps { if let Some(c) = st.cars.get_mut(i) { c.lap = l; } } }
    }

    fn net_others(&self, line: &racer_ai::line::Line) -> Vec<(f64, f64, f64)> {
        let Some(n) = self.net.as_ref().filter(|n| n.ishost) else { return Vec::new() };
        let me = n.my_id();
        n.drawn.iter().filter(|d| d.id < racer_net::AI_ID0 && d.id != me).map(|d| { let (s, lat) = project(line, d.x, d.z, None); (s, lat, d.v) }).collect()
    }

    fn remote_contacts(&mut self, pv: (f64, f64)) {
        if !self.race.go && !self.start_holding() { return; }
        if self.net_watching() { return; }
        let Some(n) = self.net.as_mut() else { return };
        let (px, pz, pth) = (self.player.car.x, self.player.car.z, self.player.car.theta);
        let drawn: Vec<crate::netrace::Drawn> = n.drawn.iter().filter(|d| d.id < racer_net::AI_ID0 || n.ishost == false).copied().collect();
        let mut hits = 0u64; let mut dmin = n.dmin;
        let mut imps = Vec::new();
        for d in &drawn {
            let (dx, dz) = (d.x - px, d.z - pz); let dist = hypot(dx, dz);
            if dist < dmin { dmin = dist; }
            if dist < 1e-3 || dist > 3.8 + 0.8 { continue; }
            let (avx, avz) = (d.v * cos(d.yaw), d.v * sin(d.yaw));
            let yaw = self.player.yaw();
            let Some(imp) = racer_glue::contact::car_contact_impulse(px, pz, pth, pv.0, pv.1, yaw, d.x, d.z, avx, avz, d.yaw, 0.0, true) else { continue };
            imps.push((imp, dx, dz));
            hits += 1;
        }
        n.hits += hits; n.dmin = dmin;
        for (imp, dx, dz) in imps {
            if self.cfg.sw.wreck && self.wreck.active {
                if let Some(b) = self.wreck.body.as_mut() { racer_glue::wreck::wrecked_bump(b, imp[0], imp[1], imp[2], imp[4]); }
            } else { self.player.bump6(imp[0], imp[1], imp[2], imp[4], imp[5], imp[6]); }
            if !(self.cfg.sw.wreck && self.wreck.active) {
                let closing = imp[3] / ((1.0 + racer_glue::contact::CAR_E) * racer_glue::contact::CAR_M / 2.0);
                if closing > 0.0 { let th = self.player.car.theta; self.pre.impact(imp[0] * cos(th) + imp[1] * sin(th), -imp[0] * sin(th) + imp[1] * cos(th), closing); }
            }
            let j = imp[3];
            let lat = -dx * sin(pth) + dz * cos(pth);
            self.ffb_jolt = clamp(-racer_ai::jsign(lat) * 0.6, -1.0, 1.0);
            self.ffb_jolt = clamp(self.ffb_jolt - racer_ai::jsign(lat) * (j / 560.0) * 0.4 - 0.5, -1.0, 1.0);
            self.stats.player_contacts += 1;
        }
    }

    fn net_send(&mut self) {
        let Some(n) = self.net.as_mut() else { return };
        let t = self.player.car.t;
        if !n.send_due(t) { return; }
        let c = &self.player.car;
        n.send_own(t, [c.x, c.y, c.z, c.theta, c.v, self.world.input.steer]);
        self.net_send_field(t);
    }

    fn net_send_field(&mut self, t: f64) {
        let pname = self.cfg_player_name().to_string();
        let field_types = self.field_types();
        let Some(n) = self.net.as_mut() else { return };
        if n.ishost && std::env::var("RACER_NET_AI").map_or(true, |v| v != "0") {
            let others: Vec<u8> = { let p = racer_build::field::ALL67.iter().position(|(nm, _)| *nm == pname).unwrap_or(0);
                (0..racer_build::field::ALL67.len()).filter(|i| *i != p).map(|i| i as u8).collect() };
            let types: Vec<u8> = (0..self.ai.len()).map(|k| field_types.get(k).copied().flatten().unwrap_or(others[k % others.len()])).collect();
            for (k, a) in self.ai.iter().enumerate() {
                let q = &a.car;
                let v = self.st.as_ref().map_or(q.v, |s| s.cars[k].v);
                n.send_ai(t, k, [q.x, q.y, q.z, q.theta, v, 0.0], types[k]);
            }
        }
    }

    pub fn field_types(&self) -> Vec<Option<u8>> {
        let specs = if !self.specs.is_empty() { self.specs.clone() } else {
            let t = std::fs::read_to_string(&self.cfg.cfg_json).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
            t.as_ref().and_then(|v| v["AISPECS"].as_array().cloned()).unwrap_or_default() };
        (0..self.ai.len()).map(|i| specs.get(i).and_then(|e| e[0].as_str()).and_then(|c| racer_build::field::ALL55.iter().position(|e| e.1 == c)
            .or_else(|| racer_build::field::ALL67.iter().position(|e| e.0 == c))).map(|p| p as u8)).collect()
    }

    fn cfg_player_name(&self) -> &str { self.cfg.build.as_ref().map_or("Lotus", |b| racer_build::field::player_chassis(&b.player)) }

    fn net_export(&mut self) {
        let Some(n) = self.net.as_ref() else { return };
        let nai = self.ai.len();
        let w = &mut self.world;
        w.poses.truncate(nai);
        let me = n.my_id();
        for slot in 0..NET_SLOTS {
            let id = slot as u8 + 1;
            let d = if id == me { None } else { n.drawn.iter().find(|d| d.id == id) };
            w.poses.push(match d { Some(d) => Pose { x: d.x, y: d.y, z: d.z, yaw: d.yaw, pitch: d.pitch, roll: d.roll }, None => HIDDEN });
        }
        let set = n.opts.set_size as usize;
        for id in 1..=n.humans() as u8 {
            let d = if id == me { None } else { n.drawn.iter().find(|d| d.id == id) };
            for v in 0..set {
                w.poses.push(match d { Some(d) if d.car as usize == v => Pose { x: d.x, y: d.y, z: d.z, yaw: d.yaw, pitch: d.pitch, roll: d.roll }, _ => HIDDEN });
            }
        }
        let total = self.race.cfg.cl_total;
        let mut stand = self.race.stand.clone();
        if n.link.watching { stand.retain(|e| e.0 != 0); }
        let live: Vec<u8> = n.drawn.iter().filter(|d| d.id < racer_net::AI_ID0).map(|d| d.id).collect();
        for (id, pr) in n.progress(total) { if live.contains(&id) || n.tracks.get(&id).map_or(false, |t| t.finish_t.is_some()) { stand.push(((nai + id as usize) as i64, pr)); } }
        stand.sort_by(|a, b| (-a.1).total_cmp(&(-b.1)));
        w.extra.retain(|(k, _)| !k.starts_with("rc.stand_") && k != "rc.cfg.nai");
        w.extra.push(("rc.cfg.nai".into(), (nai + stand.len().saturating_sub(self.race.stand.len())) as f64));
        for (k, e) in stand.iter().enumerate() { w.extra.push((format!("rc.stand_id_{}", k + 1), e.0 as f64)); w.extra.push((format!("rc.stand_pp_{}", k + 1), e.1)); }
    }

    pub fn net_peers(&self) -> usize { self.net.as_ref().map_or(0, |n| n.link.remote_poses().len()) }

    pub fn net_driver_names(&self) -> Vec<String> {
        let mut v = self.names();
        if let Some(n) = &self.net { for slot in 0..NET_SLOTS { v.push(n.name_of(slot as u8 + 1)); } }
        v
    }
}

pub fn draft_tow(fx: f64, fz: f64, ft: f64, fv: f64, leads: &[(f64, f64, f64, f64)], len: f64) -> f64 {
    if fv < 26.0 { return 0.0; }
    let (hx, hz) = (cos(ft), sin(ft));
    let mut best = 0.0;
    for l in leads {
        let (dx, dz) = (l.0 - fx, l.1 - fz); let ahead = dx * hx + dz * hz;
        if ahead < 2.0 || ahead > len { continue; }
        if (-dx * hz + dz * hx).abs() > DRAFT_LAT { continue; }
        if racer_ai::wrap_pi(l.2 - ft).abs() > 0.5 { continue; }
        best = racer_ai::max(best, TOW_MAX * (1.0 - ahead / len));
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn draft_needs_speed_and_a_car_ahead() {
        let lead = [(30.0, 0.0, 0.0, 50.0)];
        assert_eq!(draft_tow(0.0, 0.0, 0.0, 20.0, &lead, 40.0), 0.0);
        assert!((draft_tow(0.0, 0.0, 0.0, 50.0, &lead, 40.0) - TOW_MAX * (1.0 - 30.0 / 40.0)).abs() < 1e-12);
        assert_eq!(draft_tow(0.0, 0.0, 0.0, 50.0, &[(30.0, 5.0, 0.0, 50.0)], 40.0), 0.0);
        assert_eq!(draft_tow(0.0, 0.0, 0.0, 50.0, &[(-30.0, 0.0, 0.0, 50.0)], 40.0), 0.0);
    }
    #[test]
    fn projection_finds_the_foot_point() {
        let n = 200; let r = 100.0;
        let th: Vec<f64> = (0..n).map(|i| i as f64 / n as f64 * std::f64::consts::TAU).collect();
        let total = std::f64::consts::TAU * r;
        let l = racer_ai::line::Line { s: th.iter().map(|t| t * r).collect(), x: th.iter().map(|t| r * t.cos()).collect(), y: vec![0.0; n], z: th.iter().map(|t| r * t.sin()).collect(),
            th: th.iter().map(|t| t + std::f64::consts::FRAC_PI_2).collect(), k: vec![1.0 / r; n], rl: vec![0.0; n], total, pose_lerp: false, segment_tangent: false,
            catmull_tangent: false, tangent_span: 1, steer: None };
        let a = 1.234; let q = (r + 3.0) * f64::cos(a); let w = (r + 3.0) * f64::sin(a);
        let (s, lat) = project(&l, q, w, Some(a * r - 1.0));
        assert!((s - a * r).abs() < 0.05, "s {s}"); assert!((lat + 3.0).abs() < 0.05, "lat {lat}");
        let (s2, _) = project(&l, q, w, None); assert!((s2 - s).abs() < 1e-9);
    }
}

pub fn build_data_root(data: &Path) -> PathBuf {
    if let Some(d) = std::env::var_os("RACER_BUILD_DATA").filter(|d| !d.is_empty()) { return PathBuf::from(d); }
    if data.join("reference").is_dir() { return data.to_path_buf(); }
    data.parent().map(Path::to_path_buf).unwrap_or_else(|| data.to_path_buf())
}

fn build_from_data(b: &BuildSource, cfg: &SessionConfig, c: &Cfg, laps: i64, player: &mut SimCar, ai: &mut Vec<SimCar>) -> Result<BuildReport, String> {
    use racer_build::{build, session as bs};
    let refdir = bs::reference_dir(&b.data_root);
    let reflog = bs::official_ring(&refdir).ok_or_else(|| format!("no official ring session under {}", refdir.display()))?;
    let pp = bs::session_params(&reflog.with_extension("setup.txt"), "default")?;
    let mut st = bs::SessionState::from_setup(&pp)?;
    let laplen = match (&b.tab, b.laplen) { (Some(t), _) => racer_glue::tab::Tab::read(t)?.s("laplen"), (None, Some(l)) => l, _ => return Err("no ground table and no lap length".into()) };
    st.with_start_fuel(bs::fuel_start_litres(laps as f64, laplen));
    let case = player.case;
    let ix = |n: &str| case.state_names.iter().position(|s| *s == n).ok_or_else(|| format!("no state {n}"));
    let pose_of = |u0: &[f64]| -> Result<(f64, f64, f64), String> { Ok((u0[ix("X(t)")?], u0[ix("Y(t)")?], u0[ix("ψ(t)")?])) };
    let pose_p = pose_of(&player.u0)?;
    let air = bs::air_density(crate::startdata::tracksel(&cfg.track));
    let me = build::build_player(&st, &b.player, pose_p, 0.0, air)?;
    let mut rep = BuildReport { used: true, note: format!("built from {}", reflog.file_name().and_then(|s| s.to_str()).unwrap_or("?")), diffs: Vec::new(), setup: Some(pp.clone()) };
    rep.diffs.push(player.adopt_build(&me)?);
    if !ai.is_empty() {
        let names: Vec<String> = racer_build::field::field(&b.player, ai.len()).iter().map(|e| e.0.to_string()).collect();
        let nr: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        let engk = c.m.get("RAI_ENGK").and_then(|v| v.as_f64()).ok_or("no RAI_ENGK in the constants")?;
        let pose_a = pose_of(&ai[0].u0)?;
        let built = build::build_ai(&st, &nr, pose_a, crate::startdata::tracksel(&cfg.track), engk, if racer_build::field::player_chassis(&b.player) == "Lotus" { None } else { Some(racer_build::carphys::car_phys(&b.player).kr) })?;
        for (s, bc) in ai.iter_mut().zip(&built) { rep.diffs.push(s.adopt_build(bc)?); }
    }
    Ok(rep)
}
