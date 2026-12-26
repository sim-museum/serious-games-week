// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::path::PathBuf;

use racer_launcher::qsettings::Store;
use racer_launcher::replay::*;
use serde_json::{Value, json};

fn run_case(c: &Value, root: &std::path::Path) -> Vec<String> {
    let case = &c["case"];
    let d = root.join(case["name"].as_str().unwrap());
    let rd = d.join("rec");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&rd).unwrap();
    for f in case["files"].as_array().unwrap() {
        let p = rd.join(f[0].as_str().unwrap());
        std::fs::write(&p, "x").unwrap();
        let mt = std::time::UNIX_EPOCH + std::time::Duration::from_secs(f[1].as_u64().unwrap());
        std::fs::OpenOptions::new().write(true).open(&p).unwrap().set_modified(mt).unwrap();
        if f[2].as_bool() == Some(true) {
            let n = f[0].as_str().unwrap();
            std::fs::write(rd.join(format!("{}.jrt", &n[..n.len() - 4])), "x").unwrap();
        }
    }
    if case["sysimg"].as_bool() == Some(true) {
        std::fs::write(d.join("jlracer.so"), "").unwrap();
    }
    let mut store = Store::default();
    for (k, v) in case["conf"].as_object().unwrap() {
        store.set(k, match v { Value::String(s) => s.clone(), Value::Number(n) => n.as_f64().map(|f| if n.is_f64() { racer_launcher::val::py_repr(f) } else { n.to_string() }).unwrap(), o => o.to_string() });
    }
    let mut base: BTreeMap<String, String> = BTreeMap::new();
    base.insert("PATH".into(), format!("{}/bin:/nonexistent", d.display()));
    base.insert("HOME".into(), format!("{}/home", d.display()));
    for (k, v) in case["extra_env"].as_object().unwrap() {
        base.insert(k.clone(), v.as_str().unwrap().into());
    }
    base.insert("XDG_CONFIG_HOME".into(), root.join("cfg").display().to_string());
    let norm = |s: &str| s.replace(d.to_str().unwrap(), "@T@").replace(root.to_str().unwrap(), "@R@");
    let mut r = Replays::new(&rd);
    let mut last: Option<racer_launcher::launch::LaunchSpec> = None;
    let mut states: Vec<Value> = vec![];
    for op in case["ops"].as_array().unwrap() {
        match op[0].as_str().unwrap() {
            "refresh" => drop(r.refresh()),
            "select" => r.select(op[1].as_u64().unwrap() as usize),
            "watch" => {
                if let Some(s) = r.watch(&base, &d, &store) {
                    last = Some(s);
                }
            }
            "done" => r.done(),
            "out" => r.output(op[1].as_str().unwrap(), op[2].as_f64().unwrap()),
            "latest" => drop(r.show_latest(op[1].as_f64())),
            "scale" => {
                states.push(json!(["scale", text_scale(&store)]));
                continue;
            }
            "step" => {
                let k = step_text_scale(&mut store, op[1].as_i64().unwrap());
                states.push(json!(["step", k, store.get("ui/text_scale").unwrap_or("")]));
                continue;
            }
            o => panic!("op {o}"),
        }
        let items: Vec<Value> = r.files.iter().map(|f| json!([label(f), f])).collect();
        let mut s = vec![json!(items), json!(r.index.map_or(-1, |i| i as i64)), json!(r.latest), json!(r.analyse_enabled), json!(r.analyse_tip),
            json!([r.progress.value, r.progress.format, r.progress.visible]), json!(norm(&r.log)), json!(r.watch_enabled), json!(r.stop_enabled)];
        if let Some(l) = &last {
            s.push(json!([norm(&l.program), l.args.iter().map(|a| norm(a)).collect::<Vec<_>>(), norm(&l.cwd.to_string_lossy()), l.env.iter().map(|(k, v)| (k.clone(), norm(v))).collect::<BTreeMap<_, _>>()]));
        }
        states.push(Value::Array(s));
    }
    let want = c["expected"]["states"].as_array().unwrap();
    let mut bad = vec![];
    if states.len() != want.len() {
        bad.push("different number of states".into());
    }
    for (i, (g, w)) in states.iter().zip(want).enumerate() {
        if g != w {
            let (ga, wa) = (g.as_array().unwrap(), w.as_array().unwrap());
            let at = (0..ga.len().max(wa.len())).find(|k| ga.get(*k) != wa.get(*k)).unwrap_or(0);
            bad.push(format!("op {i} ({}): field {at}: rust {} python {}", case["ops"][i][0], ga.get(at).unwrap_or(&Value::Null), wa.get(at).unwrap_or(&Value::Null)));
            break;
        }
    }
    bad
}

#[test]
fn replays_and_text_size_match_the_python() {
    unsafe { std::env::set_var("SIM_RACING_DIR", std::env::temp_dir().join(format!("racer_simdir_{}", std::process::id()))) };
    let all: Value = serde_json::from_str(include_str!("oracle/oracle_replays.json")).unwrap();
    let root: PathBuf = std::env::temp_dir().join(format!("racer_replays_oracle_{}", std::process::id()));
    let (mut n, mut failed, mut report) = (0, 0, String::new());
    for c in all["cases"].as_array().unwrap() {
        n += 1;
        let bad = run_case(c, &root);
        if !bad.is_empty() {
            failed += 1;
            report.push_str(&format!("CASE {}\n  {}\n", c["case"]["name"], bad.join("\n  ")));
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    println!("replays oracle: {n} cases, {failed} with a mismatch");
    assert!(failed == 0, "{report}");
}
