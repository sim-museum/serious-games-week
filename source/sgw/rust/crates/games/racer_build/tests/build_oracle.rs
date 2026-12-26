// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_build::build::*;
use racer_build::carphys::car_phys;
use racer_build::session::*;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn dumps() -> PathBuf {
    std::env::var("RACER_BUILD_DUMPS").map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/out/r3-loop/bd"))
}
fn num(v: &Value) -> f64 {
    match v { Value::Number(n) => n.as_f64().unwrap(), Value::String(s) => match s.as_str() { "NaN" => f64::NAN, "Inf" => f64::INFINITY, "-Inf" => f64::NEG_INFINITY, _ => panic!("{s}") }, _ => panic!("{v}") }
}
fn vecn(v: &Value) -> Vec<f64> { v.as_array().unwrap().iter().map(num).collect() }
fn same(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }

fn diffs(what: &str, names: &[&str], got: &[f64], want: &[f64], out: &mut Vec<String>) {
    assert_eq!(got.len(), want.len(), "{what}: length");
    for i in 0..got.len() { if !same(got[i], want[i]) { out.push(format!("{what}[{}] {:?} -> {:?}", names.get(i).copied().unwrap_or("?"), want[i], got[i])); } }
}

fn state_for(d: &Value, data: &Path) -> SessionState {
    let reflog = official_ring(&reference_dir(data)).expect("the official ring session");
    assert_eq!(reflog.file_name().unwrap().to_str().unwrap(), d["meta"]["reflog"].as_str().unwrap(), "the default car's recording");
    let setup = reflog.with_extension("setup.txt");
    let pp = session_params(&setup, "default").unwrap();
    let mut st = SessionState::from_setup(&pp).unwrap();
    let m = &d["meta"];
    st.with_start_fuel(num(&m["fuel_start_l"]));
    assert_eq!(st.mass.to_bits(), num(&m["mass"]).to_bits(), "MASS");
    assert_eq!(st.front_frac.to_bits(), num(&m["front_frac"]).to_bits(), "FRONT_FRAC");
    assert_eq!(st.corner_w.to_vec(), vecn(&m["corner_w"]), "CORNER_W");
    assert_eq!(st.ks.to_vec(), vecn(&m["ks"]), "KS");
    assert_eq!(st.ride_h.to_vec(), vecn(&m["ride_h"]), "RIDE_H");
    assert_eq!(st.gears, vecn(&m["gears"]));
    assert_eq!(st.final_drive, num(&m["final"]));
    let ch = &st.chassis;
    assert_eq!(ch.toe.to_vec(), vecn(&m["toe"]), "toe");
    assert_eq!(ch.karb.to_vec(), vecn(&m["karb"]), "karb");
    assert_eq!(ch.cscale.to_vec(), vecn(&m["cscale"]), "cscale");
    assert_eq!(ch.bias.to_bits(), num(&m["bias"]).to_bits(), "bias");
    assert_eq!(ch.bias_p, num(&m["bias_p"]), "bias_p");
    let tr: Vec<f64> = ch.travel.iter().flat_map(|t| [t.0, t.1]).collect();
    assert_eq!(tr, vecn(&m["travel"]), "travel");
    assert_eq!(ch.camber.to_vec(), vecn(&m["camber"]), "camber");
    assert_eq!(ch.diff.unwrap().to_vec(), vecn(&m["diff"]), "diff");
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
    let want: Vec<&str> = racer_build::field::field(names[0], names.len() - 1).iter().map(|e| e.0).collect();
    assert_eq!(&names[1..], &want[..], "{tag}: the field's chassis order");
    let case = case67();
    let pn: Vec<&str> = case.param_names.to_vec();
    let mut bad = Vec::new();
    let c0 = &cars[0];
    assert_eq!(c0["params"].as_str().unwrap(), case.param_names.join("\n"), "the case's parameter layout");
    let u0w = vecn(&c0["u0"]);
    let ix = |n: &str| case.state_names.iter().position(|s| *s == n).unwrap();
    let pose = (u0w[ix("X(t)")], u0w[ix("Y(t)")], u0w[ix("ψ(t)")]);
    let air = air_density(track);
    let (zi, vi) = (case.param_names.iter().position(|n| *n == "zrFL").unwrap(), case.param_names.iter().position(|n| *n == "vrFL").unwrap());
    let (zw, vw) = (vecn(&c0["p"])[zi], vecn(&c0["p"])[vi]);
    let probe = |y0: f64| build_player(&st, names[0], pose, y0, air).unwrap();
    let (a, b) = (probe(-0.01), probe(-0.02));
    let slope = (b.p[zi] - a.p[zi]) / -0.01;
    let mut y0 = -0.01 + (zw - a.p[zi]) / slope;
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
    let me = build_player(&st, names[0], pose, y0, air).unwrap();
    diffs(&format!("{tag} player p"), &pn, &me.p, &vecn(&c0["p"]), &mut bad);
    diffs(&format!("{tag} player ini"), &[], &me.ini, &vecn(&c0["ini"]), &mut bad);
    diffs(&format!("{tag} player u0"), &[], &me.u0, &u0w, &mut bad);
    diffs(&format!("{tag} player settings"), &[], &me.settings, &vecn(&c0["settings"]), &mut bad);
    let ai_u0 = vecn(&cars[1]["u0"]);
    let apose = (ai_u0[ix("X(t)")], ai_u0[ix("Y(t)")], ai_u0[ix("ψ(t)")]);
    let k = vecn(&cars[1]["p"])[case.param_names.iter().position(|n| *n == "ekP").unwrap()];
    let ai = build_ai(&st, &names[1..], apose, track, k, if names[0] == "Lotus" { None } else { Some(car_phys(names[0]).kr) }).unwrap();
    for (i, a) in ai.iter().enumerate() {
        let w = &cars[i + 1];
        diffs(&format!("{tag} {} p", a.name), &pn, &a.p, &vecn(&w["p"]), &mut bad);
        diffs(&format!("{tag} {} ini", a.name), &[], &a.ini, &vecn(&w["ini"]), &mut bad);
        diffs(&format!("{tag} {} u0", a.name), &[], &a.u0, &vecn(&w["u0"]), &mut bad);
        diffs(&format!("{tag} {} settings", a.name), &[], &a.settings, &vecn(&w["settings"]), &mut bad);
    }
    for b in bad.iter().take(60) { eprintln!("  DIFF {b}"); }
    eprintln!("{tag}: {} cars, {} differences", names.len(), bad.len());
    assert!(bad.is_empty(), "{} differences", bad.len());
}

#[test] fn monza_1967_field() { field("mz", "monza"); }
#[test] fn watkins_glen_1967_field() { field("wg", "watglen"); }
#[test] fn monza_ferrari_player_field() { field("mzf", "monza"); }
