// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_glue::build;
use racer_session::start::{pregrid, spawn_heading};
use std::path::PathBuf;

#[test]
fn spawn_heading_and_first_grid_match_the_traced_frame() {
    racer_glue::set_hypot_fma(false);
    let root = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let tracks = std::env::var("RACER_START_TRACKS").unwrap_or_else(|_| "monza".into());
    for track in tracks.split(',') {
        let td = build::TrackData::load(&root, track).unwrap();
        let al = build::aligned_centreline(&td.trk, &td.mesh, &td.bandtag, track == "monza").unwrap();
        let fr = racer_sim::trace::read(&packd.join(format!("{track}.start.trace"))).unwrap();
        let f = &fr[0]; let g = |n: &str| f.get(n).unwrap();
        let (h, th) = (spawn_heading(&al), g("you.\u{3b8}"));
        eprintln!("{track}: heading rule {h:.7} traced {th:.7} (diff {:.2e})", h - th);
        assert!((h - th).abs() < 2e-4, "{track}: heading");
        let (terr, _) = build::terrain_from_mesh(&td.mesh, &td.bandtag, track == "monza", &al);
        let rib = racer_data::trackbuild::build_surface(&al, &terr, &racer_data::trackbuild::SurfaceOpts::default()).unwrap();
        let (dx, dz) = (rib.pos[0][0] - g("you.x"), rib.pos[0][2] - g("you.z"));
        eprintln!("{track}: ribbon node 1 ({:.5}, {:.5}) traced ({:.5}, {:.5}) diff ({dx:.2e}, {dz:.2e}) v {:.3}", rib.pos[0][0], rib.pos[0][2], g("you.x"), g("you.z"), g("you.v"));
        assert!(dx.hypot(dz) < 1e-3 + 1.2 * g("you.v") / 60.0, "{track}: spawn position");
        if std::env::var("RACER_START_DUMP").is_ok() { for (i, nm) in f.names.iter().enumerate() { if !nm.starts_with("you.") && !nm.starts_with("aiphys") && !nm.starts_with("s.") { eprintln!("  F0 {nm} = {}", f.vals[i]); } } }
        let n = 6; let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| g(&format!("ai{}.s", b + 1)).total_cmp(&g(&format!("ai{}.s", a + 1))));
        let rows = pregrid(&order);
        for i in 0..n { eprintln!("  ai{} traced s {:.4} lane {:.3} lap {} | rule {:?}", i + 1, g(&format!("ai{}.s", i + 1)), g(&format!("ai{}.lane", i + 1)), g(&format!("ai{}.lap", i + 1)), rows[i]); }
        eprintln!("  you s? lapdist {:.4}", g("you.lapdist"));
        let c = racer_ai::cfg::Cfg::load_merged(&packd, track).unwrap();
        let mut rc = racer_ai::racecraft::Rc::new(&c); let _ = rc.own_rail(&c);
        let mut worst: f64 = 0.0;
        for i in 0..n {
            let (s, lane, lap) = rows[i];
            assert!((s - g(&format!("ai{}.s", i + 1))).abs() < 1.0, "{track} ai{} s", i + 1);
            assert!((lane - g(&format!("ai{}.lane", i + 1))).abs() < 5e-3 && lap as f64 == g(&format!("ai{}.lap", i + 1)), "{track} ai{} lane/lap", i + 1);
            let (x, _y, z, t) = rc.line.pose_at(s, lane);
            let d = (x - g(&format!("aiphys{}.x", i + 1))).abs().max((z - g(&format!("aiphys{}.z", i + 1))).abs());
            worst = worst.max(d);
            assert!(d < 2e-2 && (t - g(&format!("aiphys{}.\u{3b8}", i + 1))).abs() < 5e-4, "{track} ai{} pose", i + 1);
        }
        eprintln!("{track}: first grid: s/lane/lap as traced, poses within {worst:.2e} m");
    }
}

#[test]
fn the_decision_streams_from_the_seed_match_the_first_frame() {
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let tracks = std::env::var("RACER_START_TRACKS").unwrap_or_else(|_| "monza".into());
    for track in tracks.split(',') {
        let fr = racer_sim::trace::read(&packd.join(format!("{track}.start.trace"))).unwrap(); let f = &fr[0];
        let c = racer_ai::cfg::Cfg::load_merged(&packd, track).unwrap(); let seed = c.i("AI_SEED");
        let mut x = racer_ai::rng::Xoshiro::from_seed(seed);
        let t1: Vec<f64> = (1..=40).map(|k| f.get(&format!("dec.tape1_{k}")).unwrap()).collect();
        let bad1 = t1.iter().filter(|w| x.rand().to_bits() != w.to_bits()).count();
        let mut mt = racer_ai::rng::Mt::from_seed(seed); racer_ai::field::advance(&mut mt, 6, true);
        let t2: Vec<f64> = (1..=40).map(|k| f.get(&format!("dec.tape2_{k}")).unwrap()).collect();
        let bad2 = t2.iter().filter(|w| mt.rand().to_bits() != w.to_bits()).count();
        eprintln!("{track}: tape1 {bad1} of 40 differ, tape2 {bad2} of 40 differ");
        assert_eq!((bad1, bad2), (0, 0), "{track}");
    }
}

#[test]
fn the_qualifying_order_from_the_seed_matches_julias_dump() {
    use racer_session::start::{qualifying_order, talent_spec};
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let cfg: serde_json::Value = serde_json::from_slice(&std::fs::read(packd.join("monza.cfg.json")).unwrap()).unwrap();
    let specs = cfg["AISPECS"].as_array().unwrap();
    let talents: Vec<f64> = specs.iter().map(|s| talent_spec(s[0].as_str().unwrap(), s[5].as_str().unwrap())).collect();
    assert_eq!(talents, vec![98.5, 97.5, 97.0, 91.0, 97.0, 98.0]);
    let (order, pace, gridq) = qualifying_order(1967, &[1.0; 6], &talents, 0.012, 0.5, 0.01);
    let want_pace: [f64; 6] = [1.0123617371276072, 0.9946171139230091, 0.9858525717952177, 0.9979882509634705, 1.024, 0.9906584260079444];
    let want_q: [f64; 6] = [0.9821490345045915, 0.9598622627022411, 0.9591394992814485, 0.9547282265318018, 1.0, 0.9908299281058512];
    for i in 0..6 { assert_eq!(pace[i].to_bits(), want_pace[i].to_bits(), "pace {i}"); assert_eq!(gridq[i].to_bits(), want_q[i].to_bits(), "gridq {i}"); }
    assert_eq!(order, vec![4, 5, 0, 1, 2, 3]);
}

#[test]
fn the_spawn_pose_is_bit_equal_to_julias_dump() {
    racer_glue::set_hypot_fma(false);
    let root = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let td = build::TrackData::load(&root, "monza").unwrap();
    let al = build::aligned_centreline(&td.trk, &td.mesh, &td.bandtag, true).unwrap();
    assert_eq!((al[1].0.to_bits(), al[1].1.to_bits()), (293.76227774802214f64.to_bits(), (-510.22707536109067f64).to_bits()));
    assert_eq!(spawn_heading(&al).to_bits(), 3.1109885470090677f64.to_bits());
    let (terr, _) = build::terrain_from_mesh(&td.mesh, &td.bandtag, true, &al);
    let rib = racer_data::trackbuild::build_surface(&al, &terr, &racer_data::trackbuild::SurfaceOpts::default()).unwrap();
    assert_eq!((rib.pos[0][0].to_bits(), rib.pos[0][2].to_bits()), (al[1].0.to_bits(), al[1].1.to_bits()));
    let node_angle = (rib.pos[1][2] - rib.pos[0][2]).atan2(rib.pos[1][0] - rib.pos[0][0]);
    assert!((node_angle - 3.1157914609656663).abs() < 1e-12, "spawn()'s node-to-node angle {node_angle}");
}

#[test]
fn the_placed_pose_is_the_lines_pose_at_the_grid_slot() {
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let tracks = std::env::var("RACER_START_TRACKS").unwrap_or_else(|_| "monza".into());
    for track in tracks.split(',') {
        let fr = racer_sim::trace::read(&packd.join(format!("{track}.start.trace"))).unwrap(); let f = &fr[0]; let g = |n: &str| f.get(n).unwrap();
        let c = racer_ai::cfg::Cfg::load_merged(&packd, track).unwrap();
        let mut rc = racer_ai::racecraft::Rc::new(&c); let _ = rc.own_rail(&c);
        let mut order: Vec<usize> = (0..6).collect();
        order.sort_by(|&a, &b| g(&format!("ai{}.s", b + 1)).total_cmp(&g(&format!("ai{}.s", a + 1))));
        let rows = pregrid(&order);
        let mut diff = 0.0f64;
        for i in 0..6 { let (s, lane, _) = rows[i]; let (x, _y, z, th) = rc.line.pose_at(s, lane);
            let p = format!("decc{}.", i + 1);
            let d = [(x, g(&format!("{p}x"))), (z, g(&format!("{p}z"))), (th, g(&format!("{p}th")))].iter().map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
            diff = diff.max(d); }
        eprintln!("{track}: pose_at(slot) against decc x/z/th: worst {diff:.3e}");
        assert!(diff < 1e-3, "{track}");
    }
}

#[test]
fn the_initial_decision_state_matches_the_first_frame() {
    use racer_session::start::{initial_state, qualifying_order, talent_spec};
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let tracks = std::env::var("RACER_START_TRACKS").unwrap_or_else(|_| "monza".into());
    for track in tracks.split(',') {
        let fr = racer_sim::trace::read(&packd.join(format!("{track}.start.trace"))).unwrap(); let f = &fr[0]; let g = |n: &str| f.get(n).unwrap();
        let cfgj: serde_json::Value = serde_json::from_slice(&std::fs::read(packd.join(format!("{track}.cfg.json"))).unwrap()).unwrap();
        let c = racer_ai::cfg::Cfg::load_merged(&packd, track).unwrap();
        let mut rc = racer_ai::racecraft::Rc::new(&c); let _ = rc.own_rail(&c);
        let specs = cfgj["AISPECS"].as_array().unwrap();
        let talents: Vec<f64> = specs.iter().map(|s| talent_spec(s[0].as_str().unwrap(), s[5].as_str().unwrap())).collect();
        let (order, pace, _q) = qualifying_order(c.i("AI_SEED"), &[1.0; 6], &talents, 0.012, 0.5, 0.01);
        let st = initial_state(&rc.line, g("dec.ddt"), c.i("AI_SEED"), &racer_session::start::pregrid(&order), &pace, (g("you.x"), g("you.z"), g("dec.pv")));
        let mut worst = 0.0f64; let mut bad: Vec<String> = vec![];
        let mut chk = |what: String, a: f64, b: f64| { let d = if a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) { 0.0 } else { (a - b).abs() }; if d > 1e-9 { bad.push(format!("{what}: {a} vs {b}")); } worst = worst.max(d); };
        chk("ppr.s".into(), st.ppr.0, g("dec.ppr_s")); chk("ppr.l".into(), st.ppr.1, g("dec.ppr_l")); chk("ddt".into(), st.ddt, g("dec.ddt"));
        for i in 0..6 { let p = format!("decc{}.", i + 1); let a = &st.cars[i]; let ph = &st.ph[i];
            for (nm, v) in [("s", a.s), ("v", a.v), ("lap", a.lap as f64), ("lane", a.lane), ("tlane", a.tlane), ("follow", a.follow), ("pace", a.pace), ("mishap", a.mishap),
                            ("x", ph.x), ("z", ph.z), ("th", ph.th), ("pv", ph.v), ("yaw", ph.yaw), ("onroad", 1.0), ("mnext", st.mnext[i]), ("spell_until", st.spell[i].0 as f64), ("launch", -1.0)] {
                chk(format!("{p}{nm}"), v, g(&format!("{p}{nm}"))); }
            let sl = st.slp[&(i as i64 + 1)]; chk(format!("{p}sl_l"), sl.1, g(&format!("{p}sl_l"))); chk(format!("{p}sl_t"), sl.0, g(&format!("{p}sl_t"))); }
        let w = [st.rng1.s[0], st.rng1.s[1], st.rng1.s[2], st.rng1.s[3]];
        for (k, x) in w.iter().enumerate() { chk(format!("decx1 word {k}"), ((x >> 32) as f64), g(&format!("decx1_{}", 2 * k + 1))); chk(format!("decx1 word {k} lo"), (x & 0xffff_ffff) as f64, g(&format!("decx1_{}", 2 * k + 2))); }
        eprintln!("{track}: initial state: worst {worst:.3e}, {} mismatches {:?}", bad.len(), &bad[..bad.len().min(6)]);
        assert!(bad.is_empty(), "{track}: {bad:?}");
    }
}

#[test]
fn the_cars_initial_state_is_the_start_pose_and_zeros() {
    racer_glue::set_hypot_fma(false);
    let root = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let tracks = std::env::var("RACER_START_TRACKS").unwrap_or_else(|_| "monza".into());
    for track in tracks.split(',') {
        let td = build::TrackData::load(&root, track).unwrap();
        let al = build::aligned_centreline(&td.trk, &td.mesh, &td.bandtag, track == "monza").unwrap();
        let cars: serde_json::Value = serde_json::from_slice(&std::fs::read(packd.join(format!("{track}.cars.json"))).unwrap()).unwrap();
        let cars = cars["cars"].as_array().unwrap();
        let fr = racer_sim::trace::read(&packd.join(format!("{track}.start.trace"))).unwrap(); let g = |n: &str| fr[0].get(n).unwrap();
        let c = racer_ai::cfg::Cfg::load_merged(&packd, track).unwrap();
        let mut rc = racer_ai::racecraft::Rc::new(&c); let _ = rc.own_rail(&c);
        let mut order: Vec<usize> = (0..6).collect();
        order.sort_by(|&a, &b| g(&format!("ai{}.s", b + 1)).total_cmp(&g(&format!("ai{}.s", a + 1))));
        let rows = pregrid(&order);
        let u0 = |k: usize| -> Vec<f64> { cars[k]["u0"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect() };
        let check = |k: usize, th: f64, z: f64, x: f64| {
            let u = u0(k);
            assert_eq!((u[15].to_bits(), u[16].to_bits(), u[17].to_bits()), (th.to_bits(), z.to_bits(), x.to_bits()), "{track} car {k} pose");
            assert_eq!(u[19], 209.4, "{track} car {k} idle speed");
            assert!(u.iter().enumerate().all(|(i, v)| [15, 16, 17, 19].contains(&i) || *v == 0.0), "{track} car {k}: other states are zero");
        };
        eprintln!("{track}: rule th {} z {} x {}", spawn_heading(&al), al[1].1, al[1].0);
        check(0, spawn_heading(&al), al[1].1, al[1].0);
        let (s1, l1, _) = rows[0]; let (x1, _y, z1, th1) = rc.line.pose_at(s1, l1);
        for i in 0..6 { check(i + 1, th1, z1, x1); }
        eprintln!("{track}: 7 cars' initial state = pose + idle speed + zeros, bit-equal");
    }
}

#[test]
fn the_constants_table_equals_every_packs_cfg() {
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let tracks = std::env::var("RACER_START_TRACKS").unwrap_or_else(|_| "monza".into());
    let tab = racer_session::start::cfg_constants();
    assert!(tab.len() > 100);
    for track in tracks.split(',') {
        let cfg: serde_json::Value = serde_json::from_slice(&std::fs::read(packd.join(format!("{track}.cfg.json"))).unwrap()).unwrap();
        let bad: Vec<&String> = tab.iter().filter(|(k, v)| cfg.get(k.as_str()) != Some(*v)).map(|(k, _)| k).collect();
        eprintln!("{track}: {} constants, {} differ {:?}", tab.len(), bad.len(), bad);
        assert!(bad.is_empty(), "{track}: {bad:?}");
    }
}

#[test]
fn the_paced_constants_and_talents_match_the_pack_cfg() {
    use racer_session::start::{cfg_constants, qualifying_order, talent_spec};
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let tracks = std::env::var("RACER_START_TRACKS").unwrap_or_else(|_| "monza".into());
    let k = cfg_constants(); let kf = |n: &str| k[n].as_f64().unwrap();
    for track in tracks.split(',') {
        let cfg: serde_json::Value = serde_json::from_slice(&std::fs::read(packd.join(format!("{track}.cfg.json"))).unwrap()).unwrap();
        let f = |n: &str| cfg[n].as_f64().unwrap();
        let am = racer_ai::pace::amax_paced(f("AI_PCT"), kf("RAI_SET_GRIP"), kf("RAI_PLAN_MAX"));
        assert_eq!(am.to_bits(), f("RAI_AMAX_PACED").to_bits(), "{track} amax");
        assert_eq!(racer_ai::pace::brake_paced(am).to_bits(), f("RAI_BRAKE_PACED").to_bits(), "{track} brake");
        let specs = cfg["AISPECS"].as_array().unwrap();
        let talents: Vec<f64> = specs.iter().map(|s| talent_spec(s[0].as_str().unwrap(), s[5].as_str().unwrap())).collect();
        let (_o, pace, _q) = qualifying_order(f("AI_SEED") as i64, &[1.0; 6], &talents, 0.012, 0.5, 0.01);
        let drivers: Vec<&str> = specs.iter().map(|s| s[5].as_str().unwrap()).collect();
        let (tal, aggr, minskill, mrate) = racer_session::start::field_constants(&drivers, &pace, kf("RAI_AGGR"), 0.5, 0.1, 1.0).unwrap();
        for (name, got) in [("RAI_TALENT", &tal), ("RAI_AGGR_CAR", &aggr), ("RAI_MINSKILL", &minskill), ("RAI_MRATE", &mrate)] {
            let want: Vec<f64> = cfg[name].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
            for i in 0..6 { assert_eq!(got[i].to_bits(), want[i].to_bits(), "{track} {name} {i}"); }
        }
        eprintln!("{track}: paced accelerations, talent factors and aggression bit-equal");
    }
}

#[test]
fn the_race_cfg_matches_the_first_frame() {
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    for track in std::env::var("RACER_START_TRACKS").unwrap_or_else(|_| "monza".into()).split(',') {
        let fr = racer_sim::trace::read(&packd.join(format!("{track}.start.trace"))).unwrap();
        let want = racer_race::input::Reader::default().cfg(&fr[0]).unwrap();
        let c = racer_ai::cfg::Cfg::load_merged(&packd, track).unwrap();
        let mut rc = racer_ai::racecraft::Rc::new(&c); let _ = rc.own_rail(&c);
        let got = racer_session::start::race_cfg(rc.line.total, 6, 3);
        eprintln!("{track}: race cfg {}", if format!("{got:?}") == format!("{want:?}") { "equal" } else { "DIFFERS" });
        assert_eq!(format!("{got:?}"), format!("{want:?}"), "{track}");
    }
}

#[test]
fn a_four_car_field_matches_julias_dump() {
    use racer_session::start::{qualifying_order, pregrid};
    let names: Vec<&str> = racer_build::field::field("Lotus", 4).iter().map(|e| e.0).collect();
    assert_eq!(names, vec!["Eagle", "Ferrari", "Brabham", "Cooper"]);
    let (order, pace, gridq) = qualifying_order(1967, &[1.0; 4], &[98.5, 97.5, 97.0, 91.0], 0.012, 0.5, 0.01);
    let want_pace: [f64; 4] = [1.0123617371276072, 0.9946171139230091, 0.9858525717952177, 0.9979882509634705];
    let want_q: [f64; 4] = [1.0, 0.9632692241815973, 0.9658966997388813, 0.953249203514316];
    for i in 0..4 { assert_eq!(pace[i].to_bits(), want_pace[i].to_bits(), "pace {i}"); assert_eq!(gridq[i].to_bits(), want_q[i].to_bits(), "gridq {i}"); }
    assert_eq!(order, vec![0, 2, 1, 3]);
    let g = pregrid(&order);
    assert_eq!((g[0].0, g[2].0, g[1].0, g[3].0), (36.0, 27.0, 18.0, 9.0));
}
