// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use racer_fx::adapter::{car_state, LowSpeed, TrailTable};
use racer_fx::ffb::{Config, FfbExtra, Fx};
use racer_session::{ground::Tape, Session, SessionConfig, TraceFeed};
use racer_sim::trace;
use racer_sim::world::Input;
use std::path::Path;
use std::sync::Arc;

struct Row { v: f64, tau: f64, xlvl_force: f64, force: f64 }

fn run(stem: &str, track: &str, c55: bool, stale: bool, n: usize) -> Option<Vec<Row>> {
    let d = out_dir();
    let tp = d.join(format!("{stem}.trace"));
    if !tp.exists() { eprintln!("SKIP {stem}"); return None; }
    let frames = Arc::new(trace::read(&tp).expect("trace"));
    let tape = Tape::load(&d.join(format!("{stem}.gtape"))).expect("gtape");
    let cfg = SessionConfig { cfg_json: d.join(format!("{stem}.trace.cfg.json")), cars_json: d.join(format!("{stem}.trace.cars.json")),
        track: track.into(), ground: Box::new(tape), feed: Some(TraceFeed { frames: frames.clone() }), dt: 0.016666666666666666, free: false,
        args_from_trace: true, walls_from_trace: false, glue_solids: false, build: None, sw: racer_session::Switches::all() };
    let mut s = Session::new(cfg, Path::new("/nonexistent")).unwrap();
    {
        let u0 = s.player.u0.clone(); let case = s.player.case;
        let ig = &mut s.player.car.integ;
        let (t, ts) = (ig.t, Vec::<f64>::new());
        ig.set_clock(t, 0, &ts, false);
        ig.julia_stale_first_step = stale;
        if stale {
            ig.uprev.copy_from_slice(&u0);
            let mut f = vec![0.0; u0.len()];
            (case.rhs)(&mut f, &u0, &ig.p, &ig.ini, t);
            ig.fsalfirst.copy_from_slice(&f);
        }
    }
    let syms = s.syms().to_vec(); let _ = syms;
    let low = LowSpeed::from_env();
    let mut fx = Fx::new(Config::default());
    if let Ok(p) = std::env::var("FX_TRAIL") { let t = TrailTable::load(Path::new(&p)).expect("trail"); fx.set_trail(move |s| t.eval(s)); }
    let mut ix = std::collections::HashMap::new(); let mut last = None; let mut rows = vec![];
    for k in s.frame..frames.len().min(n) {
        let f = &frames[k];
        if last.as_ref().map(|x| !Arc::ptr_eq(x, &f.names)).unwrap_or(true) { ix = index(f); last = Some(f.names.clone()); }
        let g = |nm: &str| f.get(nm).unwrap_or(0.0);
        let inp = Input { throttle: g("in.throttle"), brake: g("in.brake"), steer: g("in.steer"), clutch: g("in.clutch"),
                          shift_up: g("in.shift_up") != 0.0, shift_down: g("in.shift_down") != 0.0, autoshift: g("in.autoshift") != 0.0 };
        let w = s.step(&inp).clone();
        if !ix.contains_key("fx.ffb.code") { continue; }
        let gg = |k: &str| get(f, &ix, k).unwrap();
        let xq = gg("fx.ffb.xq") != 0.0;
        let c = car_state(&mut s.player.car, w.you.v, xq, c55, low);
        let x = FfbExtra { dt: gg("fx.ffb.a_dt"), tau: c.tau, q: c.q, jolt: gg("fx.ffb.a_jolt"), pedals: (gg("fx.ffb.a_pt"), gg("fx.ffb.a_pb")),
                           adrive: gg("fx.ffb.a_adrive") != 0.0, steer_gain: gg("fx.ffb.a_sgain") };
        let e = fx.step(&w, &x);
        rows.push(Row { v: w.you.v, tau: c.tau, xlvl_force: if xq { fx.xst[3] / Config::default().xply_fs } else { 0.0 }, force: e.force });
    }
    Some(rows)
}

#[test]
fn creep_fixed_vs_compat() {
    let n: usize = std::env::var("FX_CREEP_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(900);
    let spec = std::env::var("FX_CREEP").unwrap_or_else(|_| "fxx=watglen,fxm2=monza".into());
    for st in spec.split(',') {
        let (stem, track) = st.split_once('=').unwrap_or((st, "monza"));
        let c55 = stem.starts_with("fxx");
        if c55 && std::env::var("FX_TRAIL").is_err() { eprintln!("SKIP {stem}: needs FX_TRAIL"); continue; }
        let (Some(a), Some(b)) = (run(stem, track, c55, true, n), run(stem, track, c55, false, n)) else { continue };
        eprintln!("== {stem}: force (-1..1) per frame, stale-step compat vs FIX-1 fixed ({} ffb frames)", a.len().min(b.len()));
        let m = a.len().min(b.len());
        for (lo, hi) in [(0usize, 10usize), (10, 60), (60, 240), (240, 600), (600, 900)] {
            let (lo, hi) = (lo.min(m), hi.min(m)); if lo >= hi { continue; }
            let (mut dmax, mut fmax, mut tmax, mut vmax) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
            for i in lo..hi { dmax = dmax.max((a[i].force - b[i].force).abs()); fmax = fmax.max(a[i].force.abs().max(b[i].force.abs()));
                              tmax = tmax.max((a[i].tau - b[i].tau).abs()); vmax = vmax.max(a[i].v); }
            eprintln!("  frames {lo:>3}-{hi:<3} v<={vmax:5.2} m/s: max |force| {fmax:.4}, max |compat - fixed| force {dmax:.5} ({:.2}% of full), rim torque {tmax:.3} N m", dmax * 100.0);
        }
        for i in [0usize, 1, 2, 5, 10, 20, 40, 80, 160, 320] { if i < m { eprintln!("    frame {i:>3} v {:6.3}: compat {:+.5} fixed {:+.5}   (xlvl {:+.5} / {:+.5}; tau {:+.3} / {:+.3})", a[i].v, a[i].force, b[i].force, a[i].xlvl_force, b[i].xlvl_force, a[i].tau, b[i].tau); } }
        let last_big = (0..m).rev().find(|&i| (a[i].force - b[i].force).abs() > 0.01).map(|i| i as i64).unwrap_or(-1);
        eprintln!("  last frame with |compat - fixed| > 1% of full force: {last_big}");
    }
}
