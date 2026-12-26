// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::Path;

use racer_launcher::analyser::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

const DIR: &str = "/home/user/sgw/SAT/jrpkg/userstate/drives/juliaracer";

fn fl(v: &[f64]) -> String {
    let mut h = Sha256::new();
    for x in v {
        h.update(x.to_le_bytes());
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
fn sha(s: &str) -> String {
    Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}
fn num(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn check_lap(l: &Lap, w: &Value, what: &str, bad: &mut Vec<String>) {
    let mut chk = |name: &str, ok: bool| {
        if !ok {
            bad.push(format!("{what}: {name}"));
        }
    };
    chk("car/driver/num", l.car as u64 == w["car"].as_u64().unwrap() && w["driver"].as_str() == Some(&l.driver) && l.num == w["num"].as_i64().unwrap());
    chk("t0", l.t0 == w["t0"].as_f64().unwrap());
    chk("t1", l.t1 == w["t1"].as_f64().unwrap());
    chk("time", l.time == num(&w["time"]));
    chk("i0/i1", l.i0 as u64 == w["i0"].as_u64().unwrap() && l.i1 as u64 == w["i1"].as_u64().unwrap());
    chk("start/full/clean", Some(l.start) == w["start"].as_bool() && Some(l.full) == w["full"].as_bool() && Some(l.clean) == w["clean"].as_bool());
    chk("reached", l.reached == w["reached"].as_f64().unwrap());
    chk("splits", l.splits == w["splits"].as_array().unwrap().iter().map(num).collect::<Vec<_>>());
    chk("grid", l.dist.len() as u64 == w["n"].as_u64().unwrap() && fl(&l.dist) == w["dist"].as_str().unwrap());
    let names: Vec<&str> = w["chn"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
    chk("channel names", l.ch.iter().map(|c| c.0.as_str()).collect::<Vec<_>>() == names);
    for ((n, v), h) in l.ch.iter().zip(w["ch"].as_array().unwrap()) {
        chk(&format!("channel {n}"), fl(v) == h.as_str().unwrap());
    }
    chk("xs/zs/ds", fl(&l.xs) == w["xs"].as_str().unwrap() && fl(&l.zs) == w["zs"].as_str().unwrap() && fl(&l.ds) == w["ds"].as_str().unwrap());
    chk("label", l.label() == w["label"].as_str().unwrap());
}

#[test]
fn the_analyser_model_matches_analyser_py() {
    racer_data::names::force_show(Some(true));
    unsafe { std::env::set_var("SIM_RACING_DIR", std::env::temp_dir().join(format!("racer_simdir_{}", std::process::id()))) };
    if !Path::new(DIR).is_dir() {
        eprintln!("SKIPPED: the recordings are not on this machine ({DIR})");
        return;
    }
    let all: Value = serde_json::from_str(include_str!("oracle/oracle_analyser.json")).unwrap();
    let (mut files, mut laps, mut bad) = (0, 0, vec![]);
    for f in all["files"].as_array().unwrap() {
        let name = f["file"].as_str().unwrap();
        files += 1;
        let rep = Replay::load(&Path::new(DIR).join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut b = vec![];
        if rep.n as u64 != f["n"].as_u64().unwrap() || rep.h.ncar as u64 != f["ncar"].as_u64().unwrap() || rep.h.laplen != f["laplen"].as_f64().unwrap() || Some(rep.race) != f["race"].as_bool() {
            b.push("header".to_string());
        }
        if rep.restarts.iter().map(|k| *k as u64).collect::<Vec<_>>() != f["restarts"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect::<Vec<_>>() {
            b.push("restarts".into());
        }
        if fl(&rep.t) != f["t"].as_str().unwrap() {
            b.push("t".into());
        }
        for (c, h) in rep.cars.iter().zip(f["cars_hash"].as_array().unwrap()) {
            let got = [fl(&c.x), fl(&c.z), fl(&c.heading), fl(c.get("glong").unwrap()), fl(c.get("glat").unwrap()), fl(&c.dist)];
            for (i, (g, w)) in got.iter().zip(h.as_array().unwrap()).enumerate() {
                if g != w.as_str().unwrap() {
                    b.push(format!("car channel {}", ["x", "z", "heading", "glong", "glat", "dist"][i]));
                }
            }
        }
        for (kind, mine, theirs) in [("lap", &rep.laps, &f["laps"]), ("unfinished", &rep.unfinished, &f["unfinished"])] {
            let t = theirs.as_array().unwrap();
            if mine.len() != t.len() {
                b.push(format!("{kind}: {} rust, {} python", mine.len(), t.len()));
                continue;
            }
            for (i, (l, w)) in mine.iter().zip(t).enumerate() {
                laps += 1;
                check_lap(l, w, &format!("{kind} {i}"), &mut b);
            }
        }
        let rp = f["reports"].as_object().unwrap();
        for (name, html) in [("Session summary", rep.race_summary()), ("Lap chart", rep.lap_chart()), ("Lap by lap", rep.lap_by_lap()), ("Speed report", rep.speed_report())] {
            if sha(&html) != rp[name].as_str().unwrap() {
                b.push(format!("report {name}"));
            }
        }
        for (i, (p, w)) in rep.laps.windows(2).take(6).zip(f["pairs"].as_array().unwrap()).enumerate() {
            let sa: Vec<f64> = w["sector_a"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
            let sb: Vec<f64> = w["sector_b"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
            if sector_times(&p[0]) != sa || sector_times(&p[1]) != sb {
                b.push(format!("sector times pair {i}"));
            }
            let d = if p[0].chan("time").unwrap().len() == p[1].chan("time").unwrap().len() { Some(fl(&delta(&p[0], &p[1]))) } else { None };
            if d.as_deref() != w["delta"].as_str() {
                b.push(format!("delta pair {i}"));
            }
        }
        if !b.is_empty() {
            bad.push(format!("{name}: {}", b.into_iter().take(5).collect::<Vec<_>>().join("; ")));
        }
    }
    println!("analyser oracle: {files} recordings, {laps} laps, {} files with a mismatch", bad.len());
    assert!(bad.is_empty(), "{}", bad.iter().take(8).cloned().collect::<Vec<_>>().join("\n"));
}
