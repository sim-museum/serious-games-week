// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};
use std::rc::Rc;

use racer_launcher::garage::{GarageData, RacerMath, garage_dir};
use racer_launcher::search::*;
use serde_json::{Value, json};

const MTK: &str = "/home/user/sgw/SAT/jrpkg/juliaRacer/JuliaMotorMTK/src";

#[test]
fn classic_search_and_import_match_the_python() {
    let all: Value = serde_json::from_str(include_str!("oracle/oracle_classic.json")).unwrap();
    let t = std::env::temp_dir().join(format!("racer_classic_oracle_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&t);
    let samples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/oracle/setups_classic");
    for e in all["tree"].as_array().unwrap() {
        let dest = t.join(e[0].as_str().unwrap());
        std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
        match e[1].as_str() {
            Some(rel) => drop(std::fs::copy(samples.join(rel), &dest).unwrap()),
            None => std::fs::write(&dest, b"not a setup").unwrap(),
        }
    }
    unsafe { std::env::set_var("HOME", t.join("home")); std::env::set_var("XDG_CONFIG_HOME", t.join("cfg")); std::env::set_var("SIM_RACING_DIR", t.join("cfg/juliaRacer")) };
    let norm = |p: &Path| p.to_string_lossy().replace(t.to_str().unwrap(), "@T@");
    let roots = Roots { setups: t.join("gamesetups"), gamedata: t.join("gamedata") };
    let mut bad: Vec<String> = vec![];
    let mut n = 0;
    for (s, h) in [("", 0), ("abc", 1), (&"a".repeat(100)[..], 2)] {
        n += 1;
        if md5_hex(s.as_bytes()) != all["md5"][h][1] {
            bad.push(format!("md5 of {s:?}"));
        }
    }
    for (key, want) in all["all"].as_object().unwrap() {
        n += 1;
        let (car, first) = key.split_once('|').unwrap();
        let got: Vec<Value> = find_classic_setups_all(&roots.setups, car, if first == "None" { None } else { Some(first) })
            .into_iter().map(|(s, p, m, tr)| json!([s, norm(&p), m, tr])).collect();
        if Value::Array(got) != *want {
            bad.push(format!("search {key} differs"));
        }
    }
    for (key, want) in all["xp"].as_object().unwrap() {
        n += 1;
        let (car, track) = key.split_once('|').unwrap();
        let got = crossply_setup(&roots, car, track).map(|(p, l)| json!([norm(&p), l])).unwrap_or(Value::Null);
        if got != *want {
            bad.push(format!("crossply_setup {key}: rust {got} python {want}"));
        }
    }
    let data = GarageData::load(Path::new(MTK)).unwrap();
    let math = RacerMath::shipped();
    for e in all["import"].as_array().unwrap() {
        n += 1;
        let p = PathBuf::from(e[0].as_str().unwrap().replace("@T@", t.to_str().unwrap()));
        let got = classic_import(&data, &math, &p, e[2].as_bool().unwrap(), e[1].as_bool().unwrap()).map(|(o, n, notes)| json!([norm(&o), n, notes])).unwrap_or(Value::Null);
        if got != e[3] {
            bad.push(format!("import {} xp={} write={}: rust {got} python {}", e[0], e[1], e[2], e[3]));
        }
    }
    let cd = garage_dir().join("classic");
    let mut files = std::collections::BTreeMap::new();
    if let Ok(rd) = std::fs::read_dir(&cd) {
        for f in rd.flatten() {
            files.insert(f.file_name().to_string_lossy().to_string(), std::fs::read(f.path()).unwrap().iter().map(|b| *b as char).collect::<String>());
        }
    }
    let want = all["files"].as_object().unwrap();
    n += want.len();
    for (k, v) in want {
        if files.get(k).map(|s| s.replace(t.to_str().unwrap(), "@T@")) .as_deref() != v.as_str() {
            bad.push(format!("cache file {k} differs or is missing"));
        }
    }
    if files.len() != want.len() {
        bad.push(format!("{} cache files, python {}", files.len(), want.len()));
    }
    let mut w = racer_launcher::model::World::default();
    w.real = Some(RealClassic { roots: roots.clone(), data: Rc::new(data.clone()), math: Rc::new(RacerMath::shipped()) });
    let mut d = racer_launcher::model::Drive::load(racer_launcher::qsettings::Store::default(), &w);
    let want: Vec<String> = find_classic_setups_all(&roots.setups, "lotus", None).into_iter().map(|(_, p, _, _)| format!("classic:{}", p.display())).collect();
    let keys: Vec<String> = d.setup_keys(&w).into_iter().filter(|k| k.starts_with("classic:")).collect();
    n += 1;
    if keys != want || want.is_empty() {
        bad.push(format!("the Setup list shows {} Classic entries, the search found {}", keys.len(), want.len()));
    } else {
        d.set_setup(&w, &want[0]);
        let (base, file) = d.setup_choice(&w);
        n += 1;
        if base != "default" || !file.is_some_and(|f| f.contains("/classic/")) {
            bad.push("a chosen Classic setup does not resolve to its cached garage file".into());
        }
    }
    let _ = std::fs::remove_dir_all(&t);
    println!("classic oracle: {n} comparisons, {} mismatches", bad.len());
    assert!(bad.is_empty(), "{}", bad.iter().take(10).cloned().collect::<Vec<_>>().join("\n"));
}
