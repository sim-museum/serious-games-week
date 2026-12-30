// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cars::SimCar;
use crate::start::{self, cfg_constants, field_constants, field_constants_unrated, initial_state, pregrid, qualifying_order, spawn_heading, talent_spec};
use racer_ai::{cfg::Cfg, racecraft::State};
use serde_json::{json, Map, Value};
use std::path::Path;

pub struct DataStart {
    pub ground: crate::glue_ground::GlueGround,
    pub cfg: Cfg,
    pub player: SimCar,
    pub ai: Vec<SimCar>,
    pub state: State,
    pub rcfg: racer_race::input::Cfg,
    pub spawn: (f64, f64, f64),
    pub laplen: f64,
    pub notes: Vec<String>,
    pub x55: Option<crate::x55::X55>,
    pub ai_x55: Vec<Option<crate::x55::X55>>,
}

pub fn tracksel(folder: &str) -> &str {
    match folder { "nurburg" => "nurburgring", "zandvort" => "zandvoort", "spa67" => "spa", f => f }
}

pub fn build(data: &Path, tracks: &Path, track: &str, glue: Option<&Path>, car: &str, nai: usize, opts: &crate::SessionOpts) -> Result<DataStart, String> {
    racer_glue::set_hypot_fma(false);
    let mut notes = vec![];
    let tg = racer_glue::trackglue::TrackGlue::load_built_opt(tracks, track, glue)?;
    let td = racer_glue::build::TrackData::load(tracks, track)?;
    let monza = racer_glue::objects::Flags::for_dir(track).monza;
    let (a0, al) = racer_glue::build::aligned_pair(&td.trk, &td.mesh, &td.bandtag, monza)?;
    let laplen = tg.ground.laplen;
    let mut ground = crate::glue_ground::GlueGround::from_trackglue(tg);
    let ai_line = crate::linebuild::build_ai_line(&tracks.join(track), ground.tables(), &a0, &al);
    notes.extend(ai_line.notes.iter().cloned());
    let spawn = (al[1].0, al[1].1, spawn_heading(&al));
    let b = racer_build::session::reference_dir(&crate::session::build_data_root(data));
    let reflog = racer_build::session::official_ring(&b).ok_or_else(|| format!("no official ring session under {}", b.display()))?;
    let pp = racer_build::session::session_params(&reflog.with_extension("setup.txt"), "default")?;
    let mut st = racer_build::session::SessionState::from_setup(&pp)?;
    let laps = 3i64;
    st.with_start_fuel(racer_build::session::fuel_start_litres(laps as f64, laplen));
    let air = racer_build::session::air_density(tracksel(track));
    let y0 = { let h = ground.tables().terrain.hat3d(spawn.0, spawn.1, f64::INFINITY); if h.2 { h.0 } else { 0.0 } };
    let car55 = racer_build::field::car55_key(car);
    let rad55 = car55.is_some() && opts.radial55;
    let me = match car55 {
        Some(k) if rad55 => racer_build::build55::build_player_rad55(&st, k, (spawn.0, spawn.1, spawn.2), y0, air)?,
        Some(k) => racer_build::build55::build_player55(&st, k, (spawn.0, spawn.1, spawn.2), y0, air)?,
        None => racer_build::build::build_player(&st, car, (spawn.0, spawn.1, spawn.2), y0, air)?,
    };
    let mass = if car55.is_some() { st.mass } else { me.p[me.case.param_names.iter().position(|n| *n == "m").ok_or("no mass parameter")?] };
    let fcar = opts.field_car.as_deref().unwrap_or(car);
    let skip: Vec<&str> = opts.field_skip.iter().map(|c| c.as_str()).collect();
    let field = match car55 { Some(_) => racer_build::field::field55_skip(racer_build::field::car55_key(fcar).unwrap_or(car55.unwrap()), &skip, nai), None => racer_build::field::field_skip(fcar, &skip, nai) };
    let nai = field.len();
    let chassis: Vec<&str> = field.iter().map(|e| e.0).collect();
    let drivers: Vec<&str> = field.iter().map(|e| e.1).collect();
    let talents: Vec<f64> = field.iter().map(|e| talent_spec(e.0, e.1)).collect();
    let seed = 1967i64;
    let wet = opts.wet.clamp(1, 7); let wpace = crate::wet::wet_pace(wet);
    let (order, paces, _gridq) = qualifying_order(seed, &if car55.is_some() { vec![1.0 * wpace; nai] } else { crate::start::wet_paces(&drivers, wpace) }, &talents, 0.012, 0.5, 0.01);
    let mut base: Map<String, Value> = cfg_constants();
    let pct = opts.ai_pct.map(crate::SessionOpts::clamped_pct).unwrap_or(60.0);
    let knob = base["RAI_AGGR"].as_f64().ok_or("no RAI_AGGR")?;
    let (tal, aggr, minskill, mrate) = if car55.is_some() { field_constants_unrated(&chassis, &paces, knob, 0.5, 0.1, wpace) }
        else { field_constants(&drivers, &paces, knob, 0.5, 0.1, wpace).ok_or("a driver without a rating")? };
    if car55.is_some() { base.insert("RAI_SET_GRIP".into(), json!(0.83)); base.insert("RAI_PLAN_MAX".into(), json!(9.0)); base.insert("RAI_ENGK_GAMMA".into(), json!(1.36)); base.insert("RAI_AMAX_FULL".into(), json!(racer_ai::min(0.83 * 13.0, 9.0))); }
    let (set_grip, plan_max) = (base["RAI_SET_GRIP"].as_f64().unwrap(), base["RAI_PLAN_MAX"].as_f64().unwrap());
    let amax = racer_ai::pace::amax_paced(pct, set_grip, plan_max);
    if car55.is_some() {
        let full = racer_ai::min(set_grip * 13.0, plan_max);
        let plan = racer_ai::max(amax, full);
        base.insert("RAI_AMAX_PLAN".into(), json!(plan));
        base.insert("RAI_BRAKE_PLAN".into(), json!((0.9 * racer_ai::max(plan, full)).clamp(4.5, 12.0)));
    }
    base.insert("WETNESS".into(), json!(wet as f64));
    base.insert("AI_PCT".into(), json!(pct)); base.insert("AI_SEED".into(), json!(seed as f64));
    base.insert("RAI_AMAX_PACED".into(), json!(amax)); base.insert("RAI_BRAKE_PACED".into(), json!(racer_ai::pace::brake_paced(amax)));
    base.insert("RAI_TALENT".into(), crate::cfgbuild::jvec(&tal)); base.insert("RAI_AGGR_CAR".into(), crate::cfgbuild::jvec(&aggr));
    base.insert("RAI_MINSKILL".into(), crate::cfgbuild::jvec(&minskill)); base.insert("RAI_MRATE".into(), crate::cfgbuild::jvec(&mrate));
    base.insert("RAI_ENG".into(), crate::cfgbuild::jvec(&vec![1.0; nai]));
    base.insert("RAI_TOTAL".into(), crate::cfgbuild::jnum(ai_line.line.total));
    let label = |k: &str| -> String { racer_build::field::ALL55.iter().find(|e| e.0 == k).map_or(k, |e| e.1).to_string() };
    base.insert("AISPECS".into(), Value::Array(field.iter().map(|e| json!([label(e.0), "", "", [], "", e.1])).collect()));
    let mut cfgmap = crate::cfgbuild::derived(&ai_line, &base, &chassis, mass, ground.solids());
    let pitdata = match crate::pitbuild::build(&tracks.join(track), &td.trk, &a0, &al, &ground, nai) {
        Ok(p) => p,
        Err(e) => { notes.push(format!("no pit frame: {e}")); None }
    };
    if let Some(p) = pitdata { for (k, v) in p.keys { cfgmap.insert(k, v); } notes.extend(p.notes); }
    let cfg = Cfg { m: cfgmap };
    let engk = cfg.f("RAI_ENGK");
    let rcfg = start::race_cfg(ai_line.line.total, nai, laps);
    let slots = pregrid(&order);
    let dt = 1.0 / 60.0;
    let state = initial_state(&ai_line.line, dt, seed, &slots, &paces, (spawn.0, spawn.1, 0.0));
    let p1 = state.ph.first().map_or(spawn, |p| (p.x, p.z, p.th));
    let names: Vec<String> = chassis.iter().map(|s| s.to_string()).collect();
    let nr: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let stale = if racer_build::field::player_chassis(car) == "Lotus" { None } else { Some(racer_build::carphys::car_phys(car).kr) };
    let built = if rad55 { racer_build::build55::build_ai_rad55(&st, &nr, p1, &vec![engk; nr.len()])? }
        else if car55.is_some() { racer_build::build55::build_ai55(&st, &nr, p1, &vec![engk; nr.len()])? }
        else { racer_build::build::build_ai(&st, &nr, p1, tracksel(track), engk, stale)? };
    let mut player = SimCar::from_built(me);
    player.car.rpm = (209.4 * 60.0) / (2.0 * std::f64::consts::PI);
    player.car.v = 0.0;
    let mut ai: Vec<SimCar> = built.into_iter().map(SimCar::from_built).collect();
    for (i, c) in ai.iter_mut().enumerate() {
        let (x, z, th) = (state.ph[i].x, state.ph[i].z, state.ph[i].th);
        let h = { let r = ground.tables().terrain.hat3d(x, z, f64::INFINITY); if r.2 { r.0 } else { f64::NAN } };
        c.car.reseat(x, z, th, Some(h));
        c.car.x = x; c.car.z = z; c.car.theta = th;
    }
    let x55 = match car55 {
        Some(k) => { let kpa = racer_build::chassis::corner(&pp, "cold_pressure_kPa")?; crate::x55::X55::new(racer_build::xply::fig(k), [kpa[0] / 6.894757, kpa[1] / 6.894757, kpa[2] / 6.894757, kpa[3] / 6.894757], st.chassis.camber).map(|x| x.arm(rad55)) }
        None => None,
    };
    let ai_x55: Vec<Option<crate::x55::X55>> = chassis.iter().map(|c| if car55.is_some() && !rad55 { crate::x55::X55::for_ai(racer_build::xply::fig(c)) } else { None }).collect();
    Ok(DataStart { ground, cfg, player, ai, state, rcfg, spawn, laplen, notes, x55, ai_x55 })
}
