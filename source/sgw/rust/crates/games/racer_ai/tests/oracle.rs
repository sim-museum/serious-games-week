// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::{cfg::Cfg, dec, racecraft};
use racer_sim::{trace, world::World};
use std::path::Path;

fn bits(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }

#[test]
fn racecraft_decisions_match_julia() {
    let spec = std::env::var("RACER_AI_TRACES").unwrap_or_else(|_| "/home/user/sgw/out/r3-ai:wgc,wg1,mz1,c55,bf1b,bf2,fin3,prac2,limp1,fin4,limp3,limp4".into());
    let (dir, stems) = spec.split_once(':').unwrap();
    let (mut tot_frames, mut tot_cars, mut tot_bad, mut tot_oos) = (0u64, 0u64, 0u64, 0u64);
    for stem in stems.split(',') {
        let tp = Path::new(dir).join(format!("{stem}.bin")); let cp = Path::new(dir).join(format!("{stem}.cfg.json"));
        if !tp.exists() { eprintln!("{stem}: no trace, skipped"); continue; }
        let frames = trace::read(&tp).unwrap();
        let mut rc = racecraft::Rc::new(&Cfg::load(&cp).unwrap());
        let rail = rc.own_rail(&Cfg::load_merged(Path::new(dir), stem).unwrap()); eprintln!("{stem}: the rail is {rail:?}");
        let rc_spread = true;
        let mut mt = racer_ai::rng::Mt::from_seed(Cfg::load(&cp).unwrap().i("AI_SEED"));
        let mut ix = dec::Index::new(&frames[0]); let mut last_names = frames[0].names.clone();
        let (mut nf, mut nc, mut bad, mut oos, mut passing) = (0u64, 0u64, 0u64, 0u64, 0u64); let mut cat = [0u64; 5]; let mut kinds = std::collections::BTreeMap::<String, u64>::new();
        let mut shown = 0;
        for (fi, f) in frames.iter().enumerate() {
            if !std::sync::Arc::ptr_eq(&f.names, &last_names) { ix = dec::Index::new(f); last_names = f.names.clone(); }
            if fi % 97 == 0 {
                let w = World::from_frame(f).unwrap(); let back = w.flatten(&f.syms);
                assert_eq!(back.len(), f.vals.len(), "{stem} frame {fi}: round trip length");
                assert!(back.iter().zip(&f.vals).all(|((_, a), b)| bits(*a, *b)), "{stem} frame {fi}: round trip");
            }
            let Some(mut d) = dec::read(f, &ix, &mt) else { continue };
            if nf == 0 {
                let n = d.st.cars.len(); racer_ai::field::advance(&mut mt, n, rc_spread);
                if !rc.pk.is_race { for _ in 0..n { mt.rand(); } }
                d = dec::read(f, &ix, &mt).unwrap();
            }
            { let mut c = mt.clone(); for (k, w) in d.tape2.iter().enumerate() { assert!(bits(c.rand(), *w), "{stem} frame {fi}: generator draw {k} differs from Julia's"); } }
            let n = d.st.cars.len();
            if std::env::var("RACER_AI_FRAME").ok().and_then(|x| x.parse::<usize>().ok()) == Some(fi) {
                eprintln!("frame {fi}: clock {} ppr {:?} pv {} dec {:?}", d.st.clock, d.st.ppr, d.st.pv, d.st.dec);
                for (k, c) in d.st.cars.iter().enumerate() { eprintln!("  car {}: {:?} v_phys {} ps {:?} flags {:?}", k + 1, c, d.st.ph[k].v, d.st.ps.get(k), d.st.flags[k]); }
            }
            let outs = racecraft::decide(&rc, &mut d.st, &d.vend);
            mt = d.st.rng2.clone();
            nf += 1;
            for i in 0..n {
                let Some(e) = d.exp[i] else { continue };
                if e.oos { oos += 1; let fl = d.st.flags[i]; let k = if fl.dsq { 0 } else if fl.out { 1 } else if fl.repair { 2 } else if fl.cool { 3 } else { 4 }; cat[k] += 1;
                    let nm = |k: u8, v: &[&str]| v[k as usize].to_string(); *kinds.entry(format!("repair:{}", nm(fl.rep.0, &["-", "limp", "ppit", "dt", "dtpit", "rpit", "service", "stall", "pitout"]))).or_default() += (fl.rep.0 != 0) as u64; *kinds.entry(format!("cool:{}", nm(fl.cool_st.0, &["-", "cool", "pit", "stop", "parked"]))).or_default() += (fl.cool_st.0 != 0) as u64; if fl.spin.0 != 0 { *kinds.entry("spin".into()).or_default() += 1; } if !fl.out_t.is_nan() { *kinds.entry("retired".into()).or_default() += 1; } }
                let Some((o, _)) = outs[i] else { bad += 1; continue };
                nc += 1;
                if d.st.ps.get(i).is_some_and(|p| p.side != 0) { passing += 1; }
                let pairs = [("thr", o.thr, e.thr), ("brk", o.brk, e.brk), ("st", o.st, e.st), ("vt", o.vt, e.vt), ("tls", o.tls, e.tls), ("tlane", o.tlane, e.tlane)];
                let wrong: Vec<_> = pairs.iter().filter(|p| !bits(p.1, p.2)).collect();
                if !wrong.is_empty() {
                    bad += 1;
                    if shown < 12 || std::env::var("RACER_AI_FRAME").ok().and_then(|x| x.parse::<usize>().ok()) == Some(fi) { shown += 1; eprintln!("{stem} frame {fi} car {}: {:?}", i + 1, wrong); }
                }
            }
        }
        kinds.retain(|_, v| *v > 0); eprintln!("{stem}: branch kinds {kinds:?}");
        eprintln!("{stem}: {nf} frames, {nc} car-decisions compared, {bad} mismatches, {oos} in special branches, compared too (dsq {}, retired {}, repair {}, cool-down {}, spin recovery {}); {passing} of them while passing", cat[0], cat[1], cat[2], cat[3], cat[4]);
        tot_frames += nf; tot_cars += nc; tot_bad += bad; tot_oos += oos;
    }
    eprintln!("TOTAL: {tot_frames} frames, {tot_cars} car-decisions, {tot_bad} mismatches, {tot_oos} in special branches (all compared; none out of scope)");
    assert_eq!(tot_bad, 0);
}
