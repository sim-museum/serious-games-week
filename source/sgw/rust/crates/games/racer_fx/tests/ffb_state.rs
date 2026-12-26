// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use racer_fx::adapter::{car_state, LowSpeed, TrailTable};
use racer_fx::ffb::{Config, FfbExtra, Fx};
use racer_session::{ground::Tape, Session, SessionConfig, TraceFeed};
use racer_sim::trace;
use racer_sim::world::{Input, World};
use std::path::Path;
use std::sync::Arc;

struct Tally { contact: usize, contact_differs: usize, n: usize, lock: usize, tau_bad: usize, q_bad: usize, law_bad: usize, first_unlock: Option<usize>, cross: bool, low_frames: usize }

fn run(stem: &str, track: &str, c55: bool) -> Option<Tally> {
    let d = out_dir();
    let tp = d.join(format!("{stem}.trace"));
    if !tp.exists() { eprintln!("SKIP {stem}: no {}", tp.display()); return None; }
    let frames = Arc::new(trace::read(&tp).expect("trace"));
    let tape = Tape::load(&d.join(format!("{stem}.gtape"))).expect("gtape");
    let cfg = SessionConfig { cfg_json: d.join(format!("{stem}.trace.cfg.json")), cars_json: d.join(format!("{stem}.trace.cars.json")),
        track: track.into(), ground: Box::new(tape), feed: Some(TraceFeed { frames: frames.clone() }), dt: 0.016666666666666666, free: false,
        args_from_trace: true, walls_from_trace: std::env::var("FX_WALLS").is_ok(), glue_solids: false, build: None, sw: racer_session::Switches::all() };
    let mut s = Session::new(cfg, Path::new("/nonexistent")).unwrap();
    let syms = s.syms().to_vec();
    let low = LowSpeed::from_env();
    let mut fx = Fx::new(Config::default());
    let trail_path = std::env::var("FX_TRAIL").ok();
    if let Some(p) = &trail_path { let t = TrailTable::load(Path::new(p)).expect("trail table"); fx.set_trail(move |s| t.eval(s)); }
    let mut ix = std::collections::HashMap::new();
    let mut last_names = None;
    let mut t = Tally { contact: 0, contact_differs: 0, n: 0, lock: 0, tau_bad: 0, q_bad: 0, law_bad: 0, first_unlock: None, cross: false, low_frames: 0 };
    let mut locked = true;
    for k in 0..s.frame.min(frames.len()) {
        let f = &frames[k];
        if f.get("fx.ffb.code").is_none() { continue; }
        let ixk = index(f);
        let gg = |n: &str| get(f, &ixk, n).unwrap();
        let w = World::from_frame(f).expect("world");
        let q = if gg("fx.ffb.xq") != 0.0 { let mut a = [0.0; 8]; for i in 0..8 { a[i] = gg(&format!("fx.ffb.a_q_{}", i + 1)); } Some(a) } else { None };
        let x = FfbExtra { dt: gg("fx.ffb.a_dt"), tau: gg("fx.ffb.a_tau"), q, jolt: gg("fx.ffb.a_jolt"), pedals: (gg("fx.ffb.a_pt"), gg("fx.ffb.a_pb")),
                           adrive: gg("fx.ffb.a_adrive") != 0.0, steer_gain: gg("fx.ffb.a_sgain") };
        fx.step(&w, &x);
    }
    for k in s.frame..frames.len() {
        let f = &frames[k];
        if last_names.as_ref().map(|n| !Arc::ptr_eq(n, &f.names)).unwrap_or(true) { ix = index(f); last_names = Some(f.names.clone()); }
        let g = |nm: &str| f.get(nm).unwrap_or(0.0);
        let inp = Input { throttle: g("in.throttle"), brake: g("in.brake"), steer: g("in.steer"), clutch: g("in.clutch"),
                          shift_up: g("in.shift_up") != 0.0, shift_down: g("in.shift_down") != 0.0, autoshift: g("in.autoshift") != 0.0 };
        let pc0 = s.stats.player_contacts;
        let w: World = s.step(&inp).clone();
        let contact = s.stats.player_contacts > pc0;
        let has = ix.contains_key("fx.ffb.code");
        if !has { continue; }
        if locked {
            let mine: std::collections::HashMap<String, f64> = w.flatten(&syms).into_iter().collect();
            let ok = f.names.iter().zip(&f.vals).filter(|(n, _)| n.starts_with("you.") && !n.ends_with("lapdist") && !n.ends_with("lateral") && !n.ends_with("along")
                    && !n.ends_with("ontrack") && !n.contains("gslt")).all(|(n, v)| mine.get(n).map_or(true, |m| bits_eq(*m, *v)));
            if !ok { locked = false; t.first_unlock = Some(k); }
        }
        t.n += 1;
        if !locked { continue; }
        t.lock += 1;
        let xq = g("fx.ffb.xq") != 0.0;
        t.cross |= xq;
        let gg = |k: &str| get(f, &ix, k).unwrap_or_else(|| panic!("no {k}"));
        let mut c = car_state(&mut s.player.car, w.you.v, xq, c55, low);
        if contact { t.contact += 1; if !bits_eq(c.tau, gg("fx.ffb.a_tau")) { t.contact_differs += 1; } c.tau = gg("fx.ffb.a_tau"); if xq { let mut a = [0.0; 8]; for i in 0..8 { a[i] = gg(&format!("fx.ffb.a_q_{}", i + 1)); } c.q = Some(a); } }
        else if !bits_eq(c.tau, gg("fx.ffb.a_tau")) { t.tau_bad += 1; if t.tau_bad <= 4 { eprintln!("TAU {stem} k {k}: rust {:e} julia {:e}", c.tau, gg("fx.ffb.a_tau")); } }
        if xq && !contact {
            let q = c.q.expect("cross-ply trace but the car has no tyre state");
            if w.you.v.abs() < low.v2 { t.low_frames += 1; }
            for i in 0..8 {
                let jv = gg(&format!("fx.ffb.a_q_{}", i + 1));
                if !bits_eq(q[i], jv) { t.q_bad += 1; if t.q_bad <= 6 { eprintln!("Q{} {stem} k {k} v {:.3}: rust {:e} julia {:e}", i + 1, w.you.v, q[i], jv); } }
            }
        }
        let x = FfbExtra { dt: gg("fx.ffb.a_dt"), tau: c.tau, q: c.q, jolt: gg("fx.ffb.a_jolt"), pedals: (gg("fx.ffb.a_pt"), gg("fx.ffb.a_pb")),
                           adrive: gg("fx.ffb.a_adrive") != 0.0, steer_gain: gg("fx.ffb.a_sgain") };
        let e = fx.step(&w, &x);
        let xs: Vec<(String, f64, f64)> = if xq { vec![("xlvl".to_string(), fx.xst[3], gg("fx.ffb.xlvl"))] } else { vec![] };
        let checks = [("code", e.exit as f64, gg("fx.ffb.code")), ("f", e.force, gg("fx.ffb.f")), ("ffb_f", fx.ffb_f, gg("fx.ffb.ffb_f")), ("fy_lp", fx.fy_lp, gg("fx.ffb.fy_lp"))];
        for (nm, r, j) in checks.iter().map(|(a, b, c)| (a.to_string(), *b, *c)).chain(xs) { if !bits_eq(r, j) { t.law_bad += 1; if t.law_bad <= 6 { eprintln!("LAW {stem} k {k} {nm}: rust {r:e} julia {j:e}"); } } }
    }
    eprintln!("{stem}: {} ffb frames, {} in lockstep (first unlock {:?}); torque mismatches {}, tyre-state mismatches {} ({} low-speed frames), law mismatches {}; contact frames {} (torque differs on {})",
              t.n, t.lock, t.first_unlock, t.tau_bad, t.q_bad, t.low_frames, t.law_bad, t.contact, t.contact_differs);
    Some(t)
}

#[test]
fn law_runs_from_rust_state() {
    let spec = std::env::var("FX_STATE").unwrap_or_else(|_| "fxm2=monza,fxw2=watglen".into());
    for st in spec.split(',') {
        let (stem, track) = st.split_once('=').unwrap_or((st, "monza"));
        let c55 = std::env::var("FX_C55").map(|v| v != "0").unwrap_or(false);
        if let Some(t) = run(stem, track, c55) {
            assert!(t.lock > 0, "{stem}: the closed loop was never in lockstep");
            assert_eq!(t.tau_bad + t.q_bad + t.law_bad, 0, "{stem}: mismatches");
        }
    }
}
