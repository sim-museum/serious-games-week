// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::{cfg::Cfg, dec, racecraft, book};
use std::path::Path;

fn bits(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }

fn load_cfg(dir: &str, stem: &str) -> Cfg { Cfg::load_merged(Path::new(dir), stem).unwrap() }

fn run_env(stem: &str) -> (i64, (f64, f64), (f64, f64)) {
    let laps = match stem { "bf1" | "bf1b" | "bf2" | "limp1" | "limp2" => 3, "fin1" | "fin2" | "fin3" | "fin4" => 1, _ => 2 };
    if stem.starts_with("prac2") { (laps, (1.0, 1.0), (4.0, 4.0)) } else { (laps, (3.0, 7.0), (60.0, 240.0)) }
}

#[test]
fn closed_loop_decisions_match_julia() {
    let spec = std::env::var("RACER_AI_TRACES").unwrap_or_else(|_| "/home/user/sgw/out/r3-ai:wgc,wg1,mz1,c55,bf1b,bf2,fin3,prac2,limp1,fin4,limp3,limp4".into());
    let (dir, stems) = spec.split_once(':').unwrap();
    let inject = std::env::var("RACER_AI_NO_INJECT").is_err();
    let (mut tot_cars, mut tot_bad, mut tot_inj) = (0u64, 0u64, 0u64);
    for stem in stems.split(',') {
        let tp = Path::new(dir).join(format!("{stem}.bin")); if !tp.exists() { eprintln!("{stem}: no trace, skipped"); continue; }
        let frames = racer_sim::trace::read(&tp).unwrap();
        let own_bm = Cfg::load(&Path::new(dir).join(format!("{stem}.cfg.json"))).unwrap().has("book_misc");
        let c = load_cfg(dir, stem);
        let mut rc = racecraft::Rc::new(&c);
        let (laps, pl, pp) = run_env(stem); rc.pk.race_laps = if own_bm { c.vf("book_misc")[0] as i64 } else { laps };
        rc.pk.prac_laps = pl; rc.pk.prac_pause = pp;
        let rail = rc.own_rail(&c); eprintln!("{stem}: the rail is {rail:?}");
        let have_pit = rc.pit.is_some();
        let mut mt = racer_ai::rng::Mt::from_seed(c.i("AI_SEED"));
        let mut ix = dec::Index::new(&frames[0]); let mut last_names = frames[0].names.clone();
        let mut cl: Option<racecraft::State> = None;
        let (mut nf, mut nc, mut bad) = (0u64, 0u64, 0u64);
        let mut div = std::collections::BTreeMap::<&'static str, (u64, usize)>::new();
        let mut inj = std::collections::BTreeMap::<&'static str, u64>::new();
        let mut pitcmp = (0u64, 0u64, 0u64); let mut aimcmp = 0u64;
        let mut notes = book::Notes::default();
        let mut shown = 0;
        let mut first_bad: Option<usize> = None;
        let mut prev_upset: Vec<bool> = vec![]; let mut prev_abs: Vec<f64> = vec![];
        for (fi, f) in frames.iter().enumerate() {
            if !std::sync::Arc::ptr_eq(&f.names, &last_names) { ix = dec::Index::new(f); last_names = f.names.clone(); }
            let Some(d) = dec::read(f, &ix, &mt) else { continue };
            let t = d.st;
            let n = t.cars.len();
            let rd = dec::Rd { ix: &ix, v: &f.vals };
            let (plaps, simt) = (if rd.has("you.laps") { rd.g("you.laps") as i64 } else { 0 }, if rd.has("you.t") { rd.g("you.t") } else { 0.0 });
            if cl.is_none() {
                racer_ai::field::advance(&mut mt, n, true);
                if !rc.pk.is_race { for _ in 0..n { mt.rand(); } }
                let mut s = t.clone(); s.rng2 = mt.clone(); s.own_pit = have_pit;
                s.bk.prev_s = s.cars.iter().map(|a| a.s).collect(); s.bk.player_laps = plaps; s.bk.sim_t = simt;
                for i in 1..=n {
                    if !s.flags[i - 1].inpit { s.bk.progt.insert(i, (s.clock, s.cars[i - 1].lap as f64 * rc.line.total + s.cars[i - 1].s)); }
                    if let (Some(pf), true) = (&rc.pit, s.flags[i - 1].rep.0 == racer_ai::branches::rep::STALL) {
                        if let Some(stl) = pf.stall(i as i64) { s.bk.pith.insert(i, pf.stall_hint(stl)); }
                    }
                }
                prev_abs = (1..=n).map(|i| { let nm = format!("decc{i}.abs_sum"); if rd.has(&nm) { rd.g(&nm) } else { 0.0 } }).collect(); s.bk.abs = prev_abs.clone();
                cl = Some(s);
            } else {
                let s = cl.as_mut().unwrap();
                s.bk.prev_s = s.cars.iter().map(|a| a.s).collect();
                s.ddt = t.ddt; s.ppr = t.ppr; s.pv = t.pv; s.ph = t.ph.clone();
                for i in 0..n {
                    s.cars[i].s = t.cars[i].s; s.cars[i].v = t.cars[i].v; s.cars[i].lane = t.cars[i].lane;
                    let (fl, tf) = (&mut s.flags[i], &t.flags[i]);
                    fl.dsq = tf.dsq; fl.dsqn = tf.dsqn; fl.bfp = tf.bfp; fl.onroad = tf.onroad;
                }
                s.bk.player_laps = plaps; s.bk.sim_t = simt; s.bk.upset = prev_upset.clone();
                let tabs: Vec<f64> = (1..=n).map(|i| { let nm = format!("decc{i}.abs_sum"); if rd.has(&nm) { rd.g(&nm) } else { 0.0 } }).collect();
                s.bk.abs.resize(n, 0.0); s.bk.hit = vec![false; n];
                for i in 0..n { let d = tabs[i] - prev_abs.get(i).copied().unwrap_or(0.0); if d > 0.0 { s.bk.abs[i] += d; s.bk.hit[i] = true; } }
                prev_abs = tabs;
                notes_add(&mut notes, book::pre_step(&rc, s));
                book::latv_push(&rc, s, 0, simt, t.ppr.1);
                for i in 0..n { let (lane, g) = (s.cars[i].lane, s.flags[i].gone); if !g || true { book::latv_push(&rc, s, i as i64 + 1, simt, lane); } }
                macro_rules! cmpf { ($name:expr, $c:expr) => { if $c { let e = div.entry($name).or_insert((0, fi)); e.0 += 1; } } }
                for i in 0..n {
                    let (a, b) = (s.flags[i], t.flags[i]);
                    cmpf!("rep", a.rep.0 != b.rep.0 || !bits(a.rep.1, b.rep.1));
                    cmpf!("cool", a.cool_st.0 != b.cool_st.0 || !bits(a.cool_st.1, b.cool_st.1));
                    cmpf!("cool_t0", !bits(a.cool_t0, b.cool_t0));
                    cmpf!("out", !bits(a.out_t, b.out_t));
                    cmpf!("rec", a.rec != b.rec); cmpf!("gone", a.gone != b.gone); cmpf!("pstop", a.pstop != b.pstop);
                    cmpf!("spin", a.spin.0 != b.spin.0 || !bits(a.spin.1, b.spin.1) || !bits(a.spin.2, b.spin.2));
                    cmpf!("lap", s.cars[i].lap != t.cars[i].lap);
                    if s.cars[i].lap != t.cars[i].lap && std::env::var("RACER_AI_DEBUG").is_ok() && div["lap"].0 <= 3 { eprintln!("{stem} frame {fi} car {}: lap {} vs traced {}; prev_s {} carried s {} traced s {} total {}", i + 1, s.cars[i].lap, t.cars[i].lap, s.bk.prev_s[i], s.cars[i].s, t.cars[i].s, rc.line.total); }
                    cmpf!("tlane", !bits(s.cars[i].tlane, t.cars[i].tlane)); cmpf!("pace", !bits(s.cars[i].pace, t.cars[i].pace));
                    cmpf!("follow", !bits(s.cars[i].follow, t.cars[i].follow)); cmpf!("mishap", !bits(s.cars[i].mishap, t.cars[i].mishap));
                    if inject {
                        if !b.out_t.is_nan() && a.out_t.is_nan() { s.flags[i].out_t = b.out_t; s.flags[i].rec = false; s.flags[i].refresh(); *inj.entry("retired by the terrain/roll/crash/damage tests").or_default() += 1; }
                        if b.rep.0 == racer_ai::branches::rep::LIMP && a.rep.0 == 0 { s.flags[i].rep = b.rep; s.flags[i].refresh(); *inj.entry("damage limp").or_default() += 1; }
                    }
                }
                let dbg = |x: &dyn std::fmt::Debug| format!("{x:?}");
                cmpf!("tls", dbg(&s.tls) != dbg(&t.tls)); cmpf!("latv", dbg(&s.latv) != dbg(&t.latv)); cmpf!("lprev", dbg(&s.lprev) != dbg(&t.lprev));
                cmpf!("ps", dbg(&s.ps) != dbg(&t.ps)); cmpf!("sm", dbg(&s.sm) != dbg(&t.sm));
                if dbg(&s.sm) != dbg(&t.sm) && std::env::var("RACER_AI_DEBUG").is_ok() && div["sm"].0 <= 2 { eprintln!("{stem} frame {fi}: sm carried {:?}\n   traced {:?}", s.sm, t.sm); } cmpf!("mnext", dbg(&s.mnext) != dbg(&t.mnext));
                cmpf!("mist", { let mut a: Vec<_> = s.mist.iter().collect(); a.sort_by_key(|x| *x.0); let mut b: Vec<_> = t.mist.iter().collect(); b.sort_by_key(|x| *x.0); dbg(&a) != dbg(&b) });
                cmpf!("spell", dbg(&s.spell) != dbg(&t.spell)); cmpf!("launch", { let mut a: Vec<_> = s.launch.iter().collect(); a.sort(); let mut b: Vec<_> = t.launch.iter().collect(); b.sort(); dbg(&a) != dbg(&b) });
                cmpf!("slp", { let mut a: Vec<_> = s.slp.iter().collect(); a.sort_by_key(|x| *x.0); let mut b: Vec<_> = t.slp.iter().collect(); b.sort_by_key(|x| *x.0); dbg(&a) != dbg(&b) });
                cmpf!("env", dbg(&s.env) != dbg(&t.env)); cmpf!("dec", dbg(&s.dec) != dbg(&t.dec)); cmpf!("vprev", dbg(&s.vprev) != dbg(&t.vprev));
                cmpf!("clock", !bits(s.clock, t.clock)); cmpf!("rng1 (plan)", s.rng1.s != t.rng1.s);
                { let mut c2 = s.rng2.clone(); cmpf!("rng2 (draws)", d.tape2.iter().any(|w| !bits(c2.rand(), *w))); }
            }
            prev_upset = (1..=n).map(|i| { let (r, p) = (rd.g(&format!("aiphys{i}.roll")), rd.g(&format!("aiphys{i}.pitch"))); (r.is_finite() && r.abs() > 45f64.to_radians()) || (p.is_finite() && p.abs() > 45f64.to_radians()) }).collect();
            let s = cl.as_mut().unwrap();
            s.bk.grass = vec![false; n];
            if let Some(nf2) = frames.get(fi + 1) {
                let ix2 = if std::sync::Arc::ptr_eq(&nf2.names, &f.names) { None } else { Some(dec::Index::new(nf2)) };
                if let Some(dn) = dec::read(nf2, ix2.as_ref().unwrap_or(&ix), &mt) { for i in 0..n.min(dn.st.flags.len()) { s.bk.grass[i] = !dn.st.flags[i].onroad && d.vend.get(i).copied().unwrap_or(0.0) > 2.5; } }
            }
            let outs = racecraft::decide(&rc, s, &d.vend);
            nf += 1;
            for i in 0..n {
                if let (Some(tp), Some(Some(op))) = (t.flags[i].pitp, s.bk.own.get(i).map(|x| x.0)) {
                    pitcmp.0 += 1;
                    if !(bits(tp.sg, op.sg) && tp.close == op.close && bits(tp.lsp, op.lsp)) { pitcmp.1 += 1; if pitcmp.1 <= 3 { eprintln!("{stem} frame {fi} car {}: pit station {:?} vs traced {:?}", i + 1, op, tp); } }
                    if let (Some(tw), Some(Some(ow))) = (t.flags[i].pitw, s.bk.own.get(i).map(|x| x.1)) { aimcmp += 1; if !(bits(tw.wx, ow.wx) && bits(tw.wz, ow.wz) && tw.pulling == ow.pulling) { pitcmp.2 += 1; if pitcmp.2 <= 3 { eprintln!("{stem} frame {fi} car {}: aim point {:?} vs traced {:?}", i + 1, ow, tw); } } }
                }
                let Some(e) = d.exp[i] else { continue };
                let Some((o, _)) = outs[i] else { bad += 1; first_bad.get_or_insert(fi); continue };
                nc += 1;
                let pairs = [("thr", o.thr, e.thr), ("brk", o.brk, e.brk), ("st", o.st, e.st), ("vt", o.vt, e.vt), ("tls", o.tls, e.tls), ("tlane", o.tlane, e.tlane)];
                let wrong: Vec<_> = pairs.iter().filter(|p| !bits(p.1, p.2)).collect();
                if !wrong.is_empty() { bad += 1; first_bad.get_or_insert(fi); if shown < 6 { shown += 1; eprintln!("{stem} frame {fi} car {}: {:?}", i + 1, wrong); } }
            }
            for x in s.bk.own.iter_mut() { *x = (None, None); }
        }
        eprintln!("{stem}: closed loop: {nf} frames, {nc} car-decisions compared, {bad} mismatches (first at frame {first_bad:?}); pit answers {} compared ({} aim points): {} station, {} aim point differ{}", pitcmp.0, aimcmp, pitcmp.1, pitcmp.2, if have_pit { "" } else { " (no pit frame in the dump)" });
        eprintln!("{stem}:   carried-state differences (frames; first frame): {div:?}");
        eprintln!("{stem}:   bookkeeping events by the port: {notes:?}; injected from the trace: {inj:?}");
        tot_cars += nc; tot_bad += bad; tot_inj += inj.values().sum::<u64>();
    }
    eprintln!("CLOSED TOTAL: {tot_cars} car-decisions, {tot_bad} mismatches, {tot_inj} injections");
    assert!(tot_cars > 0, "no decisions compared");
    if std::env::var("RACER_AI_CLOSED_LOOSE").is_err() { assert_eq!(tot_bad, 0); assert_eq!(tot_inj, 0); }
}

fn notes_add(a: &mut book::Notes, b: book::Notes) { a.crossings += b.crossings; a.cool_starts += b.cool_starts; a.in_laps += b.in_laps; a.rec_set += b.rec_set; a.rec_clear += b.rec_clear; a.retired += b.retired; a.limps += b.limps; }
