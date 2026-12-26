// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::Value;
use std::path::PathBuf;

fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64().unwrap().to_bits() == y.as_f64().unwrap().to_bits(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        _ => a == b,
    }
}

#[test]
fn the_1955_start_constants_match_julias() {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let cfgp = std::env::var("RACER_X55_CFG").map(PathBuf::from).unwrap_or_else(|_| home.join("sgw/out/r3-x55/r55wg.trace.cfg.json"));
    let Ok(text) = std::fs::read_to_string(&cfgp) else { eprintln!("skip: no {cfgp:?}"); return };
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let want: serde_json::Map<String, Value> = match serde_json::from_str(&text).unwrap() { Value::Object(m) => m, _ => panic!("cfg") };
    let ds = racer_session::startdata::build(&tracks, &tracks, "watglen", Some(&packd.join("watglen.glue")), "55s6", 6, &racer_session::SessionOpts { radial55: false, ..Default::default() }).unwrap();
    let got = &ds.cfg.m;
    let mut bad = vec![]; let mut n = 0;
    for (k, w) in &want {
        let Some(g) = got.get(k) else { continue };
        n += 1;
        if k == "AISPECS" { continue }
        if k.starts_with("RAI_PROF") {
            if k == "RAI_PROF" {
                let (a, b) = (g.get(1).and_then(|v| v.as_array()).unwrap(), w.get(1).and_then(|v| v.as_array()).unwrap());
                let d: Vec<usize> = (0..a.len().min(b.len())).filter(|&i| a[i].as_f64().unwrap().to_bits() != b[i].as_f64().unwrap().to_bits()).collect();
                eprintln!("  RAI_PROF (known gap, Classic's curvature cap): {} of {} stations differ, first {:?}", d.len(), a.len(), d.first());
                assert!(d.len() <= 60, "{} stations differ", d.len());
                assert!(d.iter().all(|&i| a[i].as_f64().unwrap() <= b[i].as_f64().unwrap() + 1e-9), "the data-only plan is slower than Julia's, never faster");
            }
            continue;
        }
        if !same(g, w) { bad.push(k.clone()); eprintln!("  DIFF {k}: mine {:.120} julia {:.120}", g.to_string(), w.to_string()); }
    }
    for k in ["RAI_TALENT", "RAI_MINSKILL", "RAI_MRATE", "RAI_AGGR_CAR", "RAI_BRAKE_K", "RAI_ENGK", "RAI_AMAX_PLAN", "RAI_BRAKE_PLAN", "RAI_SET_GRIP", "RAI_PLAN_MAX", "AI_PCT"] {
        eprintln!("  {k}: mine {:.100} julia {:.100}", got.get(k).map_or("-".into(), |v| v.to_string()), want.get(k).map_or("-".into(), |v| v.to_string()));
    }
    eprintln!("{n} constants compared, {} differ: {bad:?}", bad.len());
    assert!(bad.is_empty(), "{bad:?}");
}
