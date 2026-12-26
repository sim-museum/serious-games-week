// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::{cfg::Cfg, line, profile::Prof};
use racer_ai::racecraft::Rc;
use std::path::Path;

fn same(a: &[f64], b: &[f64]) -> usize { if a.len() != b.len() { return usize::MAX; } a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits() && !(x.is_nan() && y.is_nan())).count() }

#[test]
fn line_and_profiles_match_julia() {
    let spec = std::env::var("RACER_AI_TRACES").unwrap_or_else(|_| "/home/user/sgw/out/r3-ai:wgc,mzc".into());
    let (dir, stems) = spec.split_once(':').unwrap();
    let mut bad = 0;
    for stem in stems.split(',') {
        let cp = Path::new(dir).join(format!("{stem}.cfg.json")); if !cp.exists() { continue; }
        let c = Cfg::load(&cp).unwrap();
        if let (Some(ax), Some(az)) = (c.vf_opt("aligned_x"), c.vf_opt("aligned_z")) {
            let pts: Vec<(f64, f64)> = ax.iter().zip(&az).map(|(a, b)| (*a, *b)).collect();
            let theirs = Rc::new(&c).line;
            let y = theirs.y.clone();
            let ln = line::rail_from_aligned(&pts, &|_, _| 0.0);
            let d = [("s", same(&ln.s, &theirs.s)), ("x", same(&ln.x, &theirs.x)), ("z", same(&ln.z, &theirs.z)), ("th", same(&ln.th, &theirs.th)),
                     ("k", same(&ln.k, &theirs.k)), ("rl", same(&ln.rl, &theirs.rl)), ("total", (ln.total.to_bits() != theirs.total.to_bits()) as usize)];
            eprintln!("{stem}: line of {} nodes (Julia {}): differing values {:?} (height not compared: {} values)", ln.s.len(), theirs.s.len(), d, y.len());
            if let Some(k) = (0..ln.x.len().min(theirs.x.len())).find(|&k| ln.x[k].to_bits() != theirs.x[k].to_bits()) {
                eprintln!("  first differing node {k}: x {} vs Julia {}, z {} vs {}, th {} vs {}, rl {} vs {}", ln.x[k], theirs.x[k], ln.z[k], theirs.z[k], ln.th[k], theirs.th[k], ln.rl[k], theirs.rl[k]);
            }
            let refit = ln.s.len() - (0..ln.x.len()).filter(|&k| ln.x[k].to_bits() == theirs.x[k].to_bits() && ln.z[k].to_bits() == theirs.z[k].to_bits()).count();
            eprintln!("  {stem}: {} of {} nodes exact; {refit} nodes differ (the refit region)", ln.s.len() - refit, ln.s.len());
            let allowed = if stem.starts_with("mz") { 332 } else { 0 };
            assert!(refit <= allowed, "{stem}: {refit} rail nodes differ");
            bad += d.iter().filter(|x| x.0 == "s" || x.0 == "total").map(|x| x.1).sum::<usize>();
        } else { eprintln!("{stem}: no aligned centreline in the dump, line not checked"); }
        let rc = Rc::new(&c); let pr = Prof::from_cfg(&c);
        let (a, b, late) = (c.f("RAI_AMAX_PLAN"), c.f("RAI_BRAKE_PLAN"), c.f("RAI_LATE"));
        let mut n = 0; let mut nb = 0;
        let mut chk = |name: &str, got: (Vec<f64>, Vec<f64>), want: &(Vec<f64>, Vec<f64>)| {
            let (e1, e2) = (same(&got.0, &want.0), same(&got.1, &want.1)); n += 1;
            if e1 + e2 > 0 { nb += 1; eprintln!("{stem}: plan {name}: {} stations (Julia {}), differing {e1} + {e2}", got.0.len(), want.0.len()); }
        };
        chk("dry", pr.profile(&rc.line, a, b), rc.k.prof.as_ref().unwrap());
        chk("late", pr.profile(&rc.line, a, b * late), rc.k.prof_late.as_ref().unwrap());
        for (k, p, l) in &rc.k.profs { chk(&format!("x{k}"), pr.profile(&rc.line, a, b * k), p); chk(&format!("x{k} late"), pr.profile(&rc.line, a, b * k * late), l); }
        eprintln!("{stem}: {n} speed plans compared, {nb} differ");
        bad += nb;
    }
    assert_eq!(bad, 0);
}

#[test]
fn reframed_rail_matches_julia() {
    let p = std::env::var("RACER_AI_REFRAME_CFG").unwrap_or_else(|_| "/home/user/sgw/out/r3-ai/mzr.cfg.json".into());
    if !Path::new(&p).exists() { eprintln!("{p}: not there, skipped"); return; }
    let c = Cfg::load(Path::new(&p)).unwrap();
    if !c.has("rf_pre_cr") { eprintln!("{p}: no reframe inputs, skipped"); return; }
    let zip = |a: Vec<f64>, b: Vec<f64>| -> Vec<(f64, f64)> { a.into_iter().zip(b).collect() };
    let aligned = zip(c.vf("aligned_x"), c.vf("aligned_z")); let a0 = zip(c.vf("aligned0_x"), c.vf("aligned0_z"));
    let base = line::rail_from_aligned(&aligned, &|_, _| 0.0);
    let own = line::reframe(&base, &c.vf("rf_pre_cr"), &c.vf("rf_pre_gr"), c.f("rf_pre_sgn"), &a0, &aligned, 0.5, 40.0, 250.0);
    let theirs = Rc::new(&c).line;
    let d = [("x", same(&own.x, &theirs.x)), ("z", same(&own.z, &theirs.z)), ("th", same(&own.th, &theirs.th)), ("k", same(&own.k, &theirs.k)), ("rl", same(&own.rl, &theirs.rl))];
    let nodes = (0..own.x.len()).filter(|&k| [(own.x[k], theirs.x[k]), (own.z[k], theirs.z[k]), (own.th[k], theirs.th[k]), (own.k[k], theirs.k[k]), (own.rl[k], theirs.rl[k])].iter().any(|(a, b)| a.to_bits() != b.to_bits())).count();
    eprintln!("reframed rail: {} nodes, {} differ (x/z/th/k/rl differing values {:?}); {} of the plain rail's differed", own.x.len(), nodes, d, (0..base.x.len()).filter(|&k| base.x[k].to_bits() != theirs.x[k].to_bits() || base.z[k].to_bits() != theirs.z[k].to_bits()).count());
    assert_eq!(nodes, 0);
}
