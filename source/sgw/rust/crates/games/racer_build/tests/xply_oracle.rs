// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_build::build55::*;
use racer_build::session::*;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn dumps() -> PathBuf {
    std::env::var("RACER_X55_DUMPS").map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/out/r3-x55/bd"))
}
fn num(v: &Value) -> f64 {
    match v { Value::Number(n) => n.as_f64().unwrap(), Value::String(s) => match s.as_str() { "NaN" => f64::NAN, "Inf" => f64::INFINITY, "-Inf" => f64::NEG_INFINITY, _ => panic!("{s}") }, _ => panic!("{v}") }
}
fn vecn(v: &Value) -> Vec<f64> { v.as_array().unwrap().iter().map(num).collect() }
fn same(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }
fn diffs(what: &str, names: &[&str], got: &[f64], want: &[f64], out: &mut Vec<String>) {
    assert_eq!(got.len(), want.len(), "{what}: length");
    for i in 0..got.len() { if !same(got[i], want[i]) { out.push(format!("{what}[{}] {:?} -> {:?}", names.get(i).copied().unwrap_or(&i.to_string()), want[i], got[i])); } }
}

fn state_for(d: &Value, data: &Path) -> SessionState {
    let reflog = official_ring(&reference_dir(data)).expect("the official ring session");
    assert_eq!(reflog.file_name().unwrap().to_str().unwrap(), d["meta"]["reflog"].as_str().unwrap(), "the default car's recording");
    let pp = session_params(&reflog.with_extension("setup.txt"), "default").unwrap();
    let mut st = SessionState::from_setup(&pp).unwrap();
    let m = &d["meta"];
    st.with_start_fuel(num(&m["fuel_start_l"]));
    assert_eq!(st.mass.to_bits(), num(&m["mass"]).to_bits(), "MASS");
    assert_eq!(st.front_frac.to_bits(), num(&m["front_frac"]).to_bits(), "FRONT_FRAC");
    assert_eq!(st.corner_w.to_vec(), vecn(&m["corner_w"]), "CORNER_W");
    assert_eq!(st.ks.to_vec(), vecn(&m["ks"]), "KS");
    assert_eq!(st.ride_h.to_vec(), vecn(&m["ride_h"]), "RIDE_H");
    assert_eq!(st.gears, vecn(&m["gears"]));
    assert_eq!(st.final_drive, num(&m["final"]), "FINAL (the session's, on cross-ply)");
    st
}

fn field(tag: &str, track: &str) {
    let path = dumps().join(format!("{tag}.ready.json"));
    let Ok(text) = std::fs::read_to_string(&path) else { eprintln!("skip: no dump {path:?}"); return };
    let data = default_data_root();
    if !reference_dir(&data).is_dir() { eprintln!("skip: no data root {data:?}"); return }
    let d: Value = serde_json::from_str(&text).unwrap();
    let st = state_for(&d, &data);
    let cars = d["cars"].as_array().unwrap();
    let names: Vec<&str> = cars.iter().map(|c| c["name"].as_str().unwrap()).collect();
    let mut bad = Vec::new();
    let want: Vec<&str> = racer_build::field::field55(names[0], names.len() - 1).iter().map(|e| e.0).collect();
    assert_eq!(&names[1..], &want[..], "{tag}: the 1955 field's chassis order");
    let case = case_player();
    let pn: Vec<&str> = case.param_names.to_vec();
    let c0 = &cars[0];
    assert_eq!(c0["params"].as_str().unwrap(), case.param_names.join("\n"), "the player case's parameter layout");
    let u0w = vecn(&c0["u0"]);
    let ix = |n: &str| case.state_names.iter().position(|s| *s == n).unwrap();
    let pose = (u0w[ix("X(t)")], u0w[ix("Y(t)")], u0w[ix("ψ(t)")]);
    let air = air_density(track);
    let (zi, vi) = (pn.iter().position(|n| *n == "zrFL").unwrap(), pn.iter().position(|n| *n == "vrFL").unwrap());
    let (zw, vw) = (vecn(&c0["p"])[zi], vecn(&c0["p"])[vi]);
    let probe = |y0: f64| build_player55(&st, names[0], pose, y0, air).unwrap();
    let mut y0 = -0.01;
    for _ in 0..6 {
        let (a, b) = (probe(y0), probe(y0 + 0.01));
        let slope = (b.p[zi] - a.p[zi]) / 0.01;
        y0 += (zw - a.p[zi]) / slope;
    }
    let mut found = None;
    'search: for k in 0..200i64 {
        for sgn in [1i64, -1] {
            let cand = f64::from_bits((y0.to_bits() as i64 + sgn * k) as u64);
            let m = probe(cand);
            if m.p[zi].to_bits() == zw.to_bits() && m.p[vi].to_bits() == vw.to_bits() { found = Some(cand); break 'search; }
        }
    }
    if let Some(c) = found { y0 = c; } else { eprintln!("  (y0 search: no float reproduces zr/vr)"); }
    eprintln!("{tag}: spawn ground height y0 = {y0:?}");
    let me = build_player55(&st, names[0], pose, y0, air).unwrap();
    diffs(&format!("{tag} {} player p", names[0]), &pn, &me.p, &vecn(&c0["p"]), &mut bad);
    diffs(&format!("{tag} player ini"), &[], &me.ini, &vecn(&c0["ini"]), &mut bad);
    diffs(&format!("{tag} player u0"), &[], &me.u0, &u0w, &mut bad);
    diffs(&format!("{tag} player settings"), &[], &me.settings, &vecn(&c0["settings"]), &mut bad);
    let fcase = case_field();
    let fpn: Vec<&str> = fcase.param_names.to_vec();
    assert_eq!(cars[1]["params"].as_str().unwrap(), fcase.param_names.join("\n"), "the field case's parameter layout");
    let ai_u0 = vecn(&cars[1]["u0"]);
    let apose = (ai_u0[ix("X(t)")], ai_u0[ix("Y(t)")], ai_u0[ix("ψ(t)")]);
    let ekp = fpn.iter().position(|n| *n == "ekP").unwrap();
    let engk = {
        let e0: Vec<f64> = names[1..].iter().map(|nm| ai_params55(fcase, &st, nm).unwrap()[ekp]).collect();
        let want: Vec<f64> = (1..names.len()).map(|i| vecn(&cars[i]["p"])[ekp]).collect();
        let k = want[0] / e0[0];
        let hit = (0..64i64).flat_map(|s| [s, -s]).map(|s| f64::from_bits((k.to_bits() as i64 + s) as u64))
            .find(|c| e0.iter().zip(&want).all(|(e, w)| (e * c).to_bits() == w.to_bits())).unwrap_or(k);
        vec![hit; names.len() - 1]
    };
    eprintln!("{tag}: field engine factor {:?}", engk[0]);
    let ai = build_ai55(&st, &names[1..], apose, &engk).unwrap();
    for (i, a) in ai.iter().enumerate() {
        let w = &cars[i + 1];
        diffs(&format!("{tag} {} p", a.name), &fpn, &a.p, &vecn(&w["p"]), &mut bad);
        diffs(&format!("{tag} {} ini", a.name), &[], &a.ini, &vecn(&w["ini"]), &mut bad);
        diffs(&format!("{tag} {} u0", a.name), &[], &a.u0, &vecn(&w["u0"]), &mut bad);
        diffs(&format!("{tag} {} settings", a.name), &[], &a.settings, &vecn(&w["settings"]), &mut bad);
    }
    for b in bad.iter().take(80) { eprintln!("  DIFF {b}"); }
    eprintln!("{tag}: {} cars, {} differences", names.len(), bad.len());
    assert!(bad.is_empty(), "{} differences", bad.len());
}

#[test] fn monza_1955_field() { field("x55", "monza"); }
#[test] fn watkins_glen_1955_field_player_55s6() { field("w55", "watglen"); }

#[test]
fn recorded_cases_of_a_layout_agree() {
    let Ok(text) = std::fs::read_to_string(dumps().join("x55.ready.json")) else { eprintln!("skip: no dump"); return };
    let d: Value = serde_json::from_str(&text).unwrap();
    for ci in [0usize, 1] {
        let c = &d["cars"][ci];
        let (p, ini, u0) = (vecn(&c["p"]), vecn(&c["ini"]), vecn(&c["u0"]));
        let (sn, pn) = (c["states"].as_str().unwrap(), c["params"].as_str().unwrap());
        let group: Vec<&racer_phys::cases::Case> = racer_phys::cases::CASES.iter()
            .filter(|k| k.state_names.join("\n") == sn && k.param_names.join("\n") == pn).collect();
        assert!(group.len() >= 2, "the layout has several recorded cases");
        let ix = |n: &str| group[0].state_names.iter().position(|s| *s == n).unwrap();
        let mut classes: Vec<(Vec<f64>, Vec<&str>)> = Vec::new();
        for (uu, vv, w) in [(0.0, 0.0, 0.0), (35.0, 0.4, 0.05), (62.0, -1.2, -0.3)] {
            let mut u = u0.clone();
            u[ix("u(t)")] = uu; u[ix("v(t)")] = vv; u[ix("r(t)")] = w;
            u[ix("ωe(t)")] = 520.0; u[ix("ωf(t)")] = uu / 0.3; u[ix("ωRL(t)")] = uu / 0.334; u[ix("ωRR(t)")] = uu / 0.334;
            let mut first: Option<Vec<f64>> = None;
            classes.clear();
            for k in &group {
                let mut r = vec![0.0; k.n_states]; (k.rhs)(&mut r, &u, &p, &ini, 0.0);
                let mut j = vec![0.0; k.n_states * k.n_states]; (k.jac)(&mut j, &u, &p, &ini, 0.0);
                match &first {
                    None => first = Some(r),
                    Some(r0) => assert!(r0.iter().zip(&r).all(|(a, b)| same(*a, *b)), "case {} rhs differs from {}", k.fingerprint, group[0].fingerprint),
                }
                match classes.iter_mut().find(|(j0, _)| j0.iter().zip(&j).all(|(a, b)| same(*a, *b))) {
                    Some(c) => c.1.push(k.fingerprint),
                    None => classes.push((j, vec![k.fingerprint])),
                }
            }
        }
        eprintln!("layout of car {ci}: {} recorded cases, one right-hand side, {} Jacobian classes: {:?}", group.len(), classes.len(), classes.iter().map(|c| c.1.clone()).collect::<Vec<_>>());
    }
}

#[test] fn spa_1955_field_player_55s7_eight_ai() { field("s55", "spa"); }

#[test]
fn the_1955_set_names_resolve() {
    use racer_build::field::*;
    assert_eq!(car55_key("55s6"), Some("55s6"));
    assert_eq!(car55_key("6"), Some("55s6"));
    assert_eq!(car55_key("Mercedes-Benz W196"), Some("55s6"));
    assert_eq!(car55_key("lotus"), None);
    assert_eq!(player_chassis55("nonsense"), "55s0");
    assert_eq!(field55("55s7", 8).iter().map(|e| e.0).collect::<Vec<_>>(), ["55s0", "55s1", "55s2", "55s3", "55s4", "55s5", "55s6", "55s8"]);
    assert_eq!(field55("55s0", 12).len(), 8, "at most eight AI cars");
    assert_eq!(brake_k(581.3351913907696, "55s0"), 0.7);
}
