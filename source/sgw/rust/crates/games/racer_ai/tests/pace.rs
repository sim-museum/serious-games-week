// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::{cfg::Cfg, pace, profile::Prof, racecraft::Rc};
use std::path::Path;

#[test]
fn pace_constants_match_julia() {
    let home = std::env::var("HOME").unwrap_or_default();
    let spec = std::env::var("RACER_AI_PACE").unwrap_or_else(|_| format!("{home}/sgw/out/r3-loop/start:monza,watglen"));
    let (dir, stems) = spec.split_once(':').unwrap();
    let mut n = 0;
    for stem in stems.split(',') {
        let cp = Path::new(dir).join(format!("{stem}.cfg.json")); if !cp.exists() { eprintln!("{stem}: no dump, skipped"); continue; }
        let mut c = Cfg::load(&cp).unwrap();
        if !c.has("RAI_KAPPA3") {
            let alt = std::env::var("RACER_AI_CONSTS").unwrap_or_else(|_| format!("{home}/sgw/out/r3-ai"));
            let o = Cfg::load(&Path::new(&alt).join(format!("{}.cfg.json", if stem == "monza" { "mzc" } else { "wgc" }))).unwrap();
            for (k, v) in &o.m { if !c.m.contains_key(k) { c.m.insert(k.clone(), v.clone()); } }
        }
        let rc = Rc::new(&c); let pr = Prof::from_cfg(&c);
        let ap = pace::amax_paced(c.f("AI_PCT"), c.f("RAI_SET_GRIP"), c.f("RAI_PLAN_MAX"));
        assert_eq!(ap.to_bits(), c.f("RAI_AMAX_PACED").to_bits(), "{stem}: RAI_AMAX_PACED {ap}");
        let bp = pace::brake_paced(ap);
        assert_eq!(bp.to_bits(), c.f("RAI_BRAKE_PACED").to_bits(), "{stem}: RAI_BRAKE_PACED {bp}");
        let fit = pace::Fit { ai_pct: c.f("AI_PCT"), power: c.f("RAI_POWER"), amax_plan: c.f("RAI_AMAX_PLAN"), brake_plan: c.f("RAI_BRAKE_PLAN"),
                              set_grip: c.f("RAI_SET_GRIP"), plan_max: c.f("RAI_PLAN_MAX"), gamma: 1.31 };
        let own = pr.profile(&rc.line, c.f("RAI_AMAX_PLAN"), c.f("RAI_BRAKE_PLAN")); let jp = rc.k.prof.as_ref().unwrap();
        let nd = own.1.iter().zip(&jp.1).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
        eprintln!("{stem}: profile stations {} (dump {}), differing speeds {nd}", own.1.len(), jp.1.len());
        if nd > 0 { let d: Vec<(usize, f64, f64)> = (0..own.1.len()).filter(|&k| own.1[k].to_bits() != jp.1[k].to_bits()).map(|k| (k, own.1[k], jp.1[k])).collect(); eprintln!("  first differences: {:?}", &d[..d.len().min(8)]); }
        if c.has("WETNESS") && c.f("WETNESS") > 1.0 {
            assert_eq!((own.1.len(), nd), (jp.1.len(), 0), "{stem}: the wet speed plan");
            for (k, p, l) in &rc.k.profs {
                let (a_, b_) = (c.f("RAI_AMAX_PLAN"), c.f("RAI_BRAKE_PLAN"));
                for (got, want) in [(pr.profile(&rc.line, a_, b_ * k), p), (pr.profile(&rc.line, a_, b_ * k * c.f("RAI_LATE")), l)] {
                    assert!(got.1.iter().zip(&want.1).all(|(x, y)| x.to_bits() == y.to_bits()), "{stem}: wet plan x{k}");
                }
            }
            eprintln!("{stem}: wet plans (own, late, {} per-chassis pairs) bit-equal", rc.k.profs.len());
        }
        let k = pace::engfit(&pr, &rc.line, &fit);
        eprintln!("{stem}: RAI_ENGK {k} (Julia {})", c.f("RAI_ENGK"));
        let tol = if stem == "monza" { 0.0 } else { 3e-4 };
        assert!((k - c.f("RAI_ENGK")).abs() <= tol * k && (tol > 0.0 || k.to_bits() == c.f("RAI_ENGK").to_bits()), "{stem}: RAI_ENGK {k}");
        if c.has("WETNESS") && c.f("WETNESS") > 1.0 {
            let k = pace::wet_fit(&pr, &rc.line, c.f("RAI_AMAX_PLAN"), c.f("RAI_BRAKE_PLAN"), c.f("RAI_POWER") * c.f("RAI_ENGK")).0;
            eprintln!("{stem}: wet level {} RAI_WETK {k} (Julia {})", c.f("WETNESS"), c.f("RAI_WETK"));
            assert_eq!(k.to_bits(), c.f("RAI_WETK").to_bits(), "{stem}: RAI_WETK");
        }
        n += 1;
    }
    assert!(n > 0, "no dump read");
}

#[test]
fn the_wet_plan_is_slower_and_the_fit_lifts_it() {
    let home = std::env::var("HOME").unwrap_or_default();
    let spec = std::env::var("RACER_AI_PACE").unwrap_or_else(|_| format!("{home}/sgw/out/r3-loop/start:watglen"));
    let (dir, stems) = spec.split_once(':').unwrap();
    let stem = stems.split(',').next().unwrap();
    let cp = Path::new(dir).join(format!("{stem}.cfg.json")); if !cp.exists() { eprintln!("no dump, skipped"); return; }
    let mut c = Cfg::load(&cp).unwrap();
    c.add_profile_defaults();
    let rc = Rc::new(&c);
    let mut pr = Prof::from_cfg(&c);
    pr.wet = 1; pr.wetk = 1.0;
    let (a, b) = (c.f("RAI_AMAX_PLAN"), c.f("RAI_BRAKE_PLAN"));
    let dry = pr.profile(&rc.line, a, b);
    pr.wet = 4;
    let wet1 = pr.profile_wk(&rc.line, a, b, 1.0, true);
    assert!(wet1.1.iter().zip(&dry.1).all(|(w, d)| w <= d), "the wet plan is never faster");
    assert!(wet1.1.iter().zip(&dry.1).any(|(w, d)| w < d));
    assert_eq!(pr.profile_dry(&rc.line, a, b).1.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), dry.1.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
    let power = c.f("RAI_POWER");
    let (k, td, t1) = pace::wet_fit(&pr, &rc.line, a, b, power);
    assert!(k > 1.0 && k <= pace::WETK_MAX, "{k}");
    assert!(t1 > td, "the wet plan laps slower than the dry");
    let p = pr.profile_wk(&rc.line, a, b, k, true);
    let tk = pace::proflap_w(&p.0, &p.1, power, Some(4));
    let tgt = td / racer_ai::wet::wet_pace(4);
    eprintln!("dry lap {td:.2} s, wet at 1: {t1:.2} s, fitted x{k:.4}: {tk:.2} s, target {tgt:.2} s");
    assert!(k == pace::WETK_MAX || (tk - tgt).abs() < 0.05, "the fit reaches its target");
    pr.wet = 1;
    assert_eq!(pace::wet_fit(&pr, &rc.line, a, b, power).0, 1.0, "a dry track needs no fit");
}
