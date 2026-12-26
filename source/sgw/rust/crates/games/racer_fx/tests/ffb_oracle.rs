// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use racer_fx::ffb::{Config, Fx, FfbExtra};
use racer_sim::world::World;
use std::collections::HashMap;

fn run(name: &str, cfg: Config) -> (usize, usize, usize) {
    let path = out_dir().join(format!("{name}.trace"));
    if !path.exists() { eprintln!("SKIP {name}: no {}", path.display()); return (0, 0, 0); }
    let frames = racer_sim::trace::read(&path).expect("trace");
    let mut fx = Fx::new(cfg);
    let mut trail_set = false;
    let (mut n, mut bad, mut nonzero) = (0usize, 0usize, 0usize);
    let mut ix: HashMap<String, usize> = HashMap::new();
    let mut last_names = None;
    let mut exits = [0usize; 4];
    for fr in &frames {
        if last_names.as_ref().map(|n| !std::sync::Arc::ptr_eq(n, &fr.names)).unwrap_or(true) { ix = index(fr); last_names = Some(fr.names.clone()); }
        if !ix.contains_key("fx.ffb.code") { continue; }
        let g = |k: &str| get(fr, &ix, k).unwrap_or_else(|| panic!("no {k}"));
        let w = World::from_frame(fr).expect("world");
        let xq = g("fx.ffb.xq") != 0.0;
        if xq && !trail_set {
            let p = std::env::var("FX_TRAIL").unwrap_or_else(|_| panic!("{name}: a cross-ply record needs FX_TRAIL=<crossply_ffb_data.jl> (the classic trail table)"));
            let t = racer_fx::adapter::TrailTable::load(std::path::Path::new(&p)).expect("trail table");
            fx.set_trail(move |s| t.eval(s)); trail_set = true;
        }
        let q = if xq { let mut a = [0.0; 8]; for i in 0..8 { a[i] = g(&format!("fx.ffb.a_q_{}", i + 1)); } Some(a) } else { None };
        let x = FfbExtra { dt: g("fx.ffb.a_dt"), tau: g("fx.ffb.a_tau"), q, jolt: g("fx.ffb.a_jolt"), pedals: (g("fx.ffb.a_pt"), g("fx.ffb.a_pb")),
                           adrive: g("fx.ffb.a_adrive") != 0.0, steer_gain: g("fx.ffb.a_sgain") };
        assert!(bits_eq(w.you.v, g("fx.ffb.a_v")) && bits_eq(w.session.t, g("fx.ffb.a_t")) && bits_eq(w.input.steer, g("fx.ffb.a_steer")), "{name}: world and record disagree at t {}", w.session.t);
        let e = fx.step(&w, &x);
        n += 1;
        exits[e.exit as usize] += 1;
        if e.level != 0 { nonzero += 1; }
        let checks: [(&str, f64, f64); 12] = [
            ("code", e.exit as f64, g("fx.ffb.code")), ("f", e.force, g("fx.ffb.f")), ("wrote", e.write as u8 as f64, g("fx.ffb.wrote")),
            ("aid", fx.aid_g, g("fx.ffb.aid")), ("fy_lp", fx.fy_lp, g("fx.ffb.fy_lp")), ("ffb_f", fx.ffb_f, g("fx.ffb.ffb_f")),
            ("s_sprev", fx.sprev, g("fx.ffb.s_sprev")), ("s_armed", fx.armed as u8 as f64, g("fx.ffb.s_armed")), ("s_arm_t", fx.arm_t, g("fx.ffb.s_arm_t")),
            ("s_steer0", fx.steer0, g("fx.ffb.s_steer0")), ("s_held", fx.held, g("fx.ffb.s_held")), ("s_aid_held", fx.aid_held, g("fx.ffb.s_aid_held"))];
        for (nm, r, j) in checks {
            let skip = false;
            if !skip && !bits_eq(r, j) {
                bad += 1;
                if bad <= 8 { eprintln!("MISMATCH {name} t {} {nm}: rust {r:e} julia {j:e}", w.session.t); }
            }
        }
    }
    eprintln!("{name}: {n} ffb frames, {bad} mismatches, {nonzero} nonzero levels, exits hold-ai {} hold-input {} force {}", exits[1], exits[2], exits[3]);
    (n, bad, nonzero)
}

#[test]
fn traced_races_reproduce() {
    let mut total = 0;
    for name in trace_names() {
        let (n, bad, _nz) = run(&name, Config::default());
        assert_eq!(bad, 0, "{name}: mismatches");
        total += n;
    }
    eprintln!("ffb oracle: {total} frames");
}
