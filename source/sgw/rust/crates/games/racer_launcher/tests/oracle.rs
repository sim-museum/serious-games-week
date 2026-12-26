// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::path::PathBuf;

use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use serde_json::Value;

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("racer_launcher_{}_{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn sval(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        o => o.to_string(),
    }
}

fn apply_op(d: &mut Drive, w: &World, name: &str, v: &Value) {
    let i = || v.as_i64().unwrap();
    let b = || v.as_bool().unwrap();
    let s = || v.as_str().unwrap().to_string();
    match name {
        "track" => d.set_track(w, i() as usize),
        "mode" => d.set_mode(w, i() as usize),
        "laps" => d.set_laps(i()),
        "ai" => d.set_ai(i()),
        "ai_pct" => d.set_ai_pct(i()),
        "qual" => d.qual = b(),
        "wet" => d.set_wet(i() as usize),
        "ai_style" => d.set_ai_style(&s()),
        "aggr" => d.set_aggr(v.as_f64().unwrap()),
        "inclim" => d.set_inclim(i()),
        "incmax" => d.set_incmax(i()),
        "carset" => d.set_car_set(w, &s()),
        "player" => d.set_player(w, &s()),
        "setup" => d.set_setup(w, &s()),
        "gearbox" => d.gearbox = i() as usize,
        "fuel" => d.set_fuel(i() as usize),
        "tyre" => d.set_tyre(w, &s()),
        "telemetry" | "mute" | "noffb" | "drivelog" | "replay" | "d2" => d.set_pref(name, b()),
        "res" => {
            let n = w.res_values().len();
            if (i() as usize) < n {
                d.res = i() as usize
            }
        }
        "full" => d.full = b(),
        "msaa" => d.msaa = (i() as usize).min(3),
        "segnames" => d.segnames = b(),
        "hud0" => d.hud[0] = b(),
        "hud1" => d.hud[1] = b(),
        "hud2" => d.hud[2] = b(),
        "spect" => d.spect = b(),
        "net_mode" => d.set_net_mode(i() as usize),
        "net_host" => d.net_host = s(),
        "net_port" => d.set_net_port(i()),
        "net_pw" => d.net_pw = s(),
        o => panic!("unknown op {o}"),
    }
}

fn norm(t: &std::path::Path, s: &str) -> String {
    s.replace(t.to_str().unwrap(), "@T@")
}
fn norm_map(t: &std::path::Path, m: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    m.iter().map(|(k, v)| (norm(t, k), norm(t, v))).collect()
}
fn jmap(v: &Value) -> BTreeMap<String, String> {
    v.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect()
}

fn diff(what: &str, got: &BTreeMap<String, String>, want: &BTreeMap<String, String>, out: &mut Vec<String>) {
    for (k, v) in want {
        if k == "SGW_PLAN" {
            let (a, b) = (got.get(k).and_then(|g| serde_json::from_str::<Value>(g).ok()), serde_json::from_str::<Value>(v).ok());
            if a != b || (a.is_none() && got.get(k) != Some(v)) {
                out.push(format!("{what}: SGW_PLAN differs"));
            }
            continue;
        }
        match got.get(k) {
            None => out.push(format!("{what}: missing {k}={v}")),
            Some(g) if g != v => out.push(format!("{what}: {k}: rust {g:?} python {v:?}")),
            _ => {}
        }
    }
    for (k, g) in got {
        if !want.contains_key(k) {
            out.push(format!("{what}: extra {k}={g}"));
        }
    }
}

fn run_case(c: &Value, root: &std::path::Path) -> Vec<String> {
    let mut bad = vec![];
    let case = &c["case"];
    let exp = &c["expected"];
    let t = root.join(case["name"].as_str().unwrap());
    let _ = std::fs::remove_dir_all(&t);
    for d in ["here", "bin", "home", "cfg"] {
        std::fs::create_dir_all(t.join(d)).unwrap();
    }
    if case["sysimage"].as_bool() == Some(true) {
        std::fs::write(t.join("here/jlracer.so"), "").unwrap();
    }
    match case["julia"].as_str() {
        Some("path") => {
            use std::os::unix::fs::PermissionsExt;
            std::fs::write(t.join("bin/julia"), "#!/bin/sh\n").unwrap();
            std::fs::set_permissions(t.join("bin/julia"), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        Some("juliaup") => {
            std::fs::create_dir_all(t.join("home/.juliaup/bin")).unwrap();
            std::fs::write(t.join("home/.juliaup/bin/julia"), "").unwrap();
        }
        _ => {}
    }
    let mut seed = Store::default();
    let seeded: Vec<&str> = ["session/track", "session/mode"].into_iter().filter(|k| !case["conf"].as_object().is_some_and(|c| c.contains_key(*k))).collect();
    for k in &seeded { seed.set(k, 0); }
    if let Some(conf) = case["conf"].as_object() {
        for (k, v) in conf {
            seed.set(k, sval(v));
        }
    }
    let cp = t.join("cfg/juliaRacer/launcher.conf");
    seed.save(&cp).unwrap();
    let store = Store::load(&cp);
    let mut w: World = serde_json::from_value(case.get("world").cloned().unwrap_or(Value::Object(Default::default()))).unwrap();
    let nat = exp["native"].as_array().unwrap();
    w.native_res = Some((nat[0].as_u64().unwrap() as u32, nat[1].as_u64().unwrap() as u32));
    w.gfx_julia = true;
    let mut d = Drive::load(store, &w);
    for k in seeded { d.store.map.remove(k); }
    let mut base: BTreeMap<String, String> = BTreeMap::new();
    base.insert("PATH".into(), format!("{}:/nonexistent", t.join("bin").display()));
    base.insert("HOME".into(), t.join("home").display().to_string());
    base.insert("XDG_CONFIG_HOME".into(), t.join("cfg").display().to_string());
    if let Some(e) = case["extra_env"].as_object() {
        for (k, v) in e {
            base.insert(k.clone(), sval(v));
        }
    }
    if let Some(p) = case.get("plan") {
        let raw = if let Some(s) = p.as_str() { s.to_string() } else { p.to_string() };
        base.insert("SGW_PLAN".into(), raw.clone());
        d.apply_plan(&raw);
    }
    diff("saved_load", &norm_map(&t, &d.store.map), &jmap(&exp["saved_load"]), &mut bad);
    for op in case["ops"].as_array().unwrap_or(&vec![]) {
        apply_op(&mut d, &w, op[0].as_str().unwrap(), &op[1]);
    }
    let r = d.launch(&w, &base, &t.join("here"));
    if exp["refused"].as_bool() == Some(true) {
        if r.is_ok() {
            bad.push("launched but the Python refused".into());
        }
    } else {
        match r {
            Err(e) => bad.push(format!("refused: {e}")),
            Ok(l) => {
                diff("env", &norm_map(&t, &l.env), &jmap(&exp["env"]), &mut bad);
                if norm(&t, &l.program) != exp["program"].as_str().unwrap() {
                    bad.push(format!("program: rust {} python {}", l.program, exp["program"]));
                }
                let args: Vec<String> = l.args.iter().map(|a| norm(&t, a)).collect();
                let want: Vec<String> = exp["args"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_string()).collect();
                if args != want {
                    bad.push(format!("args: rust {args:?} python {want:?}"));
                }
                if norm(&t, &l.cwd.display().to_string()) != norm(&t, exp["cwd"].as_str().unwrap()).replace("@T@/here", "@T@/here") {
                    bad.push(format!("cwd: rust {} python {}", norm(&t, &l.cwd.display().to_string()), exp["cwd"]));
                }
            }
        }
    }
    diff("saved", &norm_map(&t, &d.store.map), &jmap(&exp["saved"]), &mut bad);
    bad
}

#[test]
fn the_launch_contract_matches_the_python_launcher() {
    unsafe { iq_common::test_support::scratch_home_once("racer_oracle") };
    unsafe { std::env::set_var("SIM_RACING_DIR", std::env::temp_dir().join(format!("racer_simdir_{}", std::process::id()))) };
    let all: Value = serde_json::from_str(include_str!("oracle/oracle.json")).unwrap();
    let root = tmp("oracle");
    let (mut n, mut failed) = (0, 0);
    let mut report = String::new();
    for c in all["cases"].as_array().unwrap() {
        n += 1;
        let bad = run_case(c, &root);
        if !bad.is_empty() {
            failed += 1;
            report.push_str(&format!("CASE {}\n  {}\n", c["case"]["name"], bad.join("\n  ")));
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    println!("oracle: {n} cases compared, {failed} with a mismatch");
    assert!(failed == 0, "{report}\n{failed} of {n} cases differ");
}
