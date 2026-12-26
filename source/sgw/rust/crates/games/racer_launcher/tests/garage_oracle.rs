// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};
use std::rc::Rc;

use racer_launcher::garage::*;
use serde_json::{Value, json};

const MTK: &str = "/home/user/sgw/SAT/jrpkg/juliaRacer/JuliaMotorMTK/src";

fn norm(t: &Path, s: &str) -> String {
    s.replace(t.to_str().unwrap(), "@T@")
}

fn run_case(c: &Value, data: &Rc<GarageData>, root: &Path, setups: &Path) -> Vec<String> {
    let case = &c["case"];
    let exp = &c["expected"];
    let t = root.join(case["name"].as_str().unwrap().chars().take(80).collect::<String>());
    let _ = std::fs::remove_dir_all(&t);
    unsafe {
        std::env::set_var("HOME", t.join("home")); std::env::set_var("XDG_CONFIG_HOME", t.join("cfg"));
        std::env::set_var("SIM_RACING_DIR", t.join("cfg/juliaRacer"));
        for k in ["JM_GARAGESRC", "JM_XPLY_CLASSICUNITS", "JM_XPLY_RAMPS"] {
            std::env::remove_var(k);
        }
        if let Some(e) = case["env"].as_object() {
            for (k, v) in e {
                std::env::set_var(k, v.as_str().unwrap());
            }
        }
    }
    let gd = garage_dir();
    if let Some(f) = case["files"].as_object() {
        std::fs::create_dir_all(&gd).unwrap();
        for (n, text) in f {
            std::fs::write(gd.join(n), text.as_str().unwrap().replace("@G@", gd.to_str().unwrap())).unwrap();
        }
    }
    let mut g = Garage::new(data.clone(), Rc::new(RacerMath::shipped()), Choice { base: "default".into(), named: None, name: None });
    g.track = case["track"].as_str().map(|s| s.to_string());
    g.crossply = case["crossply"].as_bool() == Some(true);
    let mut log: Vec<Value> = vec![];
    let path_of = |n: &str| gd.join(format!("{n}.toml"));
    for a in case["actions"].as_array().unwrap() {
        let s = |i: usize| a[i].as_str().unwrap().to_string();
        let f = |i: usize| a[i].as_f64().unwrap();
        let u = |i: usize| a[i].as_u64().unwrap() as usize;
        match a[0].as_str().unwrap() {
            "choice" => {
                let name = a[2].as_str().map(|s| s.to_string());
                g.choice = Choice { base: s(1), named: name.as_ref().map(|n| path_of(n).to_string_lossy().to_string()), name };
                g.load_session(a.get(3).and_then(|x| x.as_bool()).unwrap_or(true));
            }
            "corner" => g.set_corner(&s(1), u(2), f(3)),
            "scalar" => g.set_scalar(&s(1), f(2)),
            "option" => g.set_option(&s(1), u(2)),
            "gear" => g.set_gear(u(1), u(2)),
            "reset" => g.reset(),
            "save" => {
                let n = g.save_named(&s(1), a[2].as_bool().unwrap(), a[3].as_str(), a[4].as_str());
                log.push(json!(["save", n]));
            }
            "import" => {
                let r = g.import_classic_file(&setups.join(s(1)));
                match r {
                    Ok(notes) => log.push(json!(["import", notes])),
                    Err(e) => log.push(json!(["import-error", e])),
                }
                log.push(json!(["status", g.status]));
            }
            "load" => g.load_session(a[1].as_bool().unwrap()),
            "launch" => log.push(json!(["launch", g.garage_file_for_launch().map(|p| norm(&t, &p.to_string_lossy()))])),
            "use" => g.use_garage = a[1].as_bool().unwrap(),
            "car" => {
                let names = ["lotus", "eagle", "ferrari", "brabham", "cooper", "honda", "brm"];
                let l = s(1).to_lowercase();
                g.car_key = if names.contains(&l.as_str()) { l } else { "lotus".into() };
            }
            "track" => g.track = Some(s(1)),
            "crossply" => g.crossply = a[1].as_bool().unwrap(),
            "export" => {
                std::fs::create_dir_all(t.join("export")).unwrap();
                let fn_ = t.join("export").join(s(1));
                match g.export_classic_file(&fn_) {
                    Ok(notes) => log.push(json!(["export", notes, std::fs::read(&fn_).unwrap().iter().map(|b| format!("{b:02x}")).collect::<String>()])),
                    Err(e) => log.push(json!(["export-error", e])),
                }
            }
            "modified" => log.push(json!(["modified", g.is_modified()])),
            "setups" => {
                let l: Vec<Value> = named_setups(a[1].as_str(), a[2].as_str()).iter().map(|(n, p, b)| json!([n, norm(&t, &p.to_string_lossy()), b])).collect();
                log.push(json!(["setups", l]));
            }
            "tags" => {
                let (c, tr) = setup_tags(&path_of(&s(1)), &s(1));
                log.push(json!(["tags", [c, tr]]));
            }
            "track_in_name" => log.push(json!(["track_in_name", track_in_name(&s(1))])),
            o => panic!("unknown action {o}"),
        }
    }
    let mut bad = vec![];
    let mut files = std::collections::BTreeMap::new();
    for e in std::fs::read_dir(&gd).into_iter().flatten().flatten() {
        let bytes = std::fs::read(e.path()).unwrap();
        files.insert(e.file_name().to_string_lossy().to_string(), norm(&t, &bytes.iter().map(|b| *b as char).collect::<String>()));
    }
    let want = exp["files"].as_object().unwrap();
    for (n, w) in want {
        match files.get(n) {
            None => bad.push(format!("missing file {n}")),
            Some(g) if g != w.as_str().unwrap() => {
                let w = w.as_str().unwrap();
                let at = g.chars().zip(w.chars()).position(|(x, y)| x != y).unwrap_or(g.len().min(w.len()));
                bad.push(format!("file {n} differs at {at}: rust ...{} | python ...{}", &g[at.saturating_sub(40)..(at + 60).min(g.len())], &w[at.saturating_sub(40)..(at + 60).min(w.len())]));
            }
            _ => {}
        }
    }
    for n in files.keys() {
        if !want.contains_key(n) {
            bad.push(format!("extra file {n}"));
        }
    }
    let want_log = exp["log"].as_array().unwrap();
    if want_log.len() != log.len() {
        bad.push(format!("log length rust {} python {}", log.len(), want_log.len()));
    }
    for (r, p) in log.iter().zip(want_log) {
        if r != p {
            bad.push(format!("log: rust {r} python {p}"));
        }
    }
    bad
}

#[test]
fn the_garage_files_match_the_python_garage() {
    let data = Rc::new(GarageData::load(Path::new(MTK)).expect("garage data"));
    let all: Value = serde_json::from_str(include_str!("oracle/oracle_garage.json")).unwrap();
    let setups = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/oracle/setups");
    let root = std::env::temp_dir().join(format!("racer_garage_oracle_{}", std::process::id()));
    let (mut n, mut failed, mut report) = (0, 0, String::new());
    for c in all["cases"].as_array().unwrap() {
        n += 1;
        let bad = run_case(c, &data, &root, &setups);
        if !bad.is_empty() {
            failed += 1;
            if failed <= 12 {
                report.push_str(&format!("CASE {}\n  {}\n", c["case"]["name"], bad.iter().take(4).cloned().collect::<Vec<_>>().join("\n  ")));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    println!("garage oracle: {n} cases, {failed} with a mismatch");
    assert!(failed == 0, "{report}\n{failed} of {n} cases differ");
}
