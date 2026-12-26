// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::carset::{self, ModSet};
use racer_data::value::{self, Value::*, Value};
use std::path::PathBuf;

fn oracle() -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var("RACER_ORACLE").unwrap_or("/home/user/sgw/out/r3-data/oracle".into()));
    p.join("classic55.json").exists().then_some(p)
}
const GAMEDATA: &str = "/home/user/sgw/SAT/jrpkg/data/gamedata";

#[test]
fn classic55_and_consts() {
    let Some(o) = oracle() else { return };
    let c = value::classic55();
    assert_eq!(c.to_json(), std::fs::read_to_string(o.join("classic55.json")).unwrap(), "classic55 data differs from Julia's");
    let cars = c.get("cars").unwrap();
    let s0 = cars.get("s0").unwrap();
    assert_eq!(s0.get("folder").unwrap().str(), Some("brabham"));
    assert_eq!(s0.get("torque").unwrap().at(0).unwrap().at(1).unwrap().f64(), Some(178.36));
    assert_eq!(value::carset_consts().to_json(), std::fs::read_to_string(o.join("carset_consts.json")).unwrap(), "carset constants differ from Julia's");
    eprintln!("classic55_data + carset constants: identical to Julia");
}

fn s(x: &str) -> Value { Str(x.into()) }
fn dict(m: &std::collections::BTreeMap<String, String>, norm: &dyn Fn(&str) -> String) -> Value {
    Dict(m.iter().map(|(k, v)| (k.clone(), s(&norm(v)))).collect())
}

#[test]
fn modset_55_rows() {
    let Some(o) = oracle() else { return };
    let cache = PathBuf::from("/home/user/sgw/out/r3-data/rust-texcache");
    let _ = std::fs::remove_dir_all(&cache);
    let cache_s = cache.to_string_lossy().into_owned();
    let norm = |p: &str| -> String {
        let p = p.replace(&cache_s, "<cache>");
        match p.rfind('-') { Some(i) if p[i + 1..].bytes().all(|c| c.is_ascii_hexdigit()) && !p[i + 1..].is_empty() => p[..i].to_string(), _ => p }
    };
    let root = PathBuf::from(GAMEDATA);
    let ms: ModSet = carset::modset_specs(&root, "55", carset::carset_ident("55").unwrap(), &cache, true).unwrap();
    let rows = Array(ms.rows.iter().map(|r| Tuple(vec![s(&r.key), s(&norm(&r.view)), s(&r.body), Tuple(r.wheels.iter().map(|w| s(w)).collect()), s(&r.wrap), s(&r.driver)])).collect());
    let drv = Dict(ms.driver.iter().map(|(k, f)| {
        let names = ["quickness", "smoothness", "experience", "hype", "magic_grip", "aggression"];
        (k.clone(), Named(names.iter().zip(f.0.iter()).map(|(n, x)| (n.to_string(), F64(*x))).collect()))
    }).collect());
    let extra = Named(vec![("display".into(), dict(&ms.display, &|x| x.to_string())), ("folder".into(), dict(&ms.folder, &norm)), ("driver".into(), drv), ("wav".into(), dict(&ms.wav, &|x| x.to_string()))]);
    let mut paces = vec![];
    let tr = root.join("tracks");
    let mut dirs: Vec<String> = std::fs::read_dir(&tr).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    dirs.sort();
    for d in dirs {
        for env in [None, Some("1.5"), Some("x"), Some("")] {
            let p = carset::set_pace("55", &tr.join(&d), env, true).unwrap();
            paces.push(Tuple(vec![s(&d), s(env.unwrap_or("-")), F64(p)]));
        }
    }
    let all = Named(vec![("rows".into(), rows), ("extra".into(), extra), ("pace".into(), Array(paces))]);
    let ours = all.to_json();
    let theirs = std::fs::read_to_string(o.join("carset_rows.json")).unwrap();
    if ours != theirs {
        let i = ours.chars().zip(theirs.chars()).take_while(|(a, b)| a == b).count();
        eprintln!("ours  {}\njulia {}", ours.chars().skip(i.saturating_sub(80)).take(200).collect::<String>(), theirs.chars().skip(i.saturating_sub(80)).take(200).collect::<String>());
    }
    assert_eq!(ours, theirs);
    eprintln!("modset_specs(55): {} rows, {} pace cases, identical to Julia", ms.rows.len(), 24);
}
