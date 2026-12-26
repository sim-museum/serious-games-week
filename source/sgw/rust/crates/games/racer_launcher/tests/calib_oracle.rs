// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

use racer_launcher::calib::*;
use serde_json::{Value, json};

const PY: &str = "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native/juliaRacer.py";

fn default_match() -> String {
    let src = std::fs::read_to_string(PY).unwrap();
    let re = regex::Regex::new(r#""([a-z0-9 ]+)" in lab\.lower\(\)"#).unwrap();
    re.captures(&src).unwrap()[1].to_string()
}
fn neutral(dm: &str, s: &str) -> String {
    s.replace(dm, "@DM@")
}
fn map_json(m: &JoyMap) -> Value {
    let c = |x: &Ctrl| json!([x.axis, x.a, x.b]);
    json!([c(&m.steer), c(&m.throttle), c(&m.brake), c(&m.clutch), m.up_btn, m.dn_btn, m.clutch_btn, m.fullscreen_btn, m.map_btn, m.aidrive_btn, m.pause_btn, m.deadzone, m.wheel_half_deg])
}

fn run_case(c: &Value, root: &Path, dm: &str) -> Vec<String> {
    let case = &c["case"];
    let exp = &c["expected"];
    let d = root.join(case["name"].as_str().unwrap());
    let _ = std::fs::remove_dir_all(&d);
    for (rel, txt) in case["files"].as_object().unwrap() {
        let p = d.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, txt.as_str().unwrap().replace("@DM@", dm)).unwrap();
    }
    let paths = CalPaths { conf: d.join("joystick.conf"), profile_dir: d.join("joystick_profiles"), builtin_dir: d.join("controller_profiles") };
    let mut cal = Calibrator::new(paths.clone(), dm, "2026-12-01");
    let mut bad = vec![];
    let (mut states, mut extra) = (vec![], vec![]);
    let nm = |s: &str| neutral(dm, s).replace(d.to_str().unwrap(), "@T@");
    for op in case["ops"].as_array().unwrap() {
        match op[0].as_str().unwrap() {
            "joy" => {
                let j = Joy { present: op[1].as_bool().unwrap(), name: op[2].as_str().unwrap().into(), axes: op[3].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect(), buttons: op[4].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect(), ..Default::default() };
                cal.frame(&j);
            }
            "start" => drop(cal.start_wizard()),
            "capture" => cal.capture(),
            "skip" => cal.skip(),
            "clutch_btn" => cal.clutch_use_button(),
            "clutch_skip" => cal.clutch_skip(),
            "save" => cal.save(),
            "autodetect" => cal.set_autodetect(),
            "profile" => cal.use_profile(op[1].as_u64().unwrap() as usize),
            "profiles" => extra.push(json!(["profiles", paths.saved_profiles().iter().map(|(l, p)| json!([neutral(dm, l), nm(&p.to_string_lossy())])).collect::<Vec<_>>()])),
            "resolve" => {
                let name = op[1].as_str().unwrap();
                let (m, src) = paths.resolve(name, dm);
                extra.push(json!(["resolve", name, neutral(dm, &src), map_json(&m)]));
            }
            o => panic!("op {o}"),
        }
        let ai = STEPS.iter().position(|k| *k == "autoshift").unwrap();
        while (ai..ai + 4).contains(&cal.step) {
            cal.skip();
        }
        let st = if cal.step > ai { cal.step - 4 } else { cal.step };
        states.push(json!([st, nm(&cal.capl), nm(&cal.using)]));
    }
    let want = exp["states"].as_array().unwrap();
    for (i, (g, w)) in states.iter().zip(want).enumerate() {
        if g != w {
            bad.push(format!("state after op {i} ({}): rust {g} python {w}", case["ops"][i][0]));
            break;
        }
    }
    let we = exp["extra"].as_array().unwrap();
    for (g, w) in extra.iter().zip(we) {
        if g != w {
            bad.push(format!("rust {g} python {w}"));
        }
    }
    let mut files = std::collections::BTreeMap::new();
    fn walk(dir: &Path, base: &Path, out: &mut std::collections::BTreeMap<String, String>) {
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, base, out)
                } else {
                    out.insert(p.strip_prefix(base).unwrap().to_string_lossy().to_string(), String::from_utf8_lossy(&std::fs::read(&p).unwrap()).into_owned());
                }
            }
        }
    }
    walk(&d, &d, &mut files);
    let wf = exp["files"].as_object().unwrap();
    for (k, v) in wf {
        match files.get(k) {
            Some(g) if nm(g) == v.as_str().unwrap() => {}
            Some(g) => bad.push(format!("file {k} differs:\n{}\nvs python\n{}", nm(g), v.as_str().unwrap())),
            None => bad.push(format!("file {k} missing")),
        }
    }
    for k in files.keys() {
        if !wf.contains_key(k) && !k.starts_with("controller_profiles") {
            bad.push(format!("extra file {k}"));
        }
    }
    bad
}

#[test]
fn calibration_matches_the_python_calibrate_tab() {
    unsafe { std::env::set_var("SIM_RACING_DIR", std::env::temp_dir().join(format!("racer_simdir_{}", std::process::id()))) };
    let all: Value = serde_json::from_str(include_str!("oracle/oracle_calib.json")).unwrap();
    let dm = default_match();
    let root: PathBuf = std::env::temp_dir().join(format!("racer_calib_oracle_{}", std::process::id()));
    let (mut n, mut ops, mut failed, mut report) = (0, 0, 0, String::new());
    for c in all["cases"].as_array().unwrap() {
        n += 1;
        ops += c["case"]["ops"].as_array().unwrap().len();
        let bad = run_case(c, &root, &dm);
        if !bad.is_empty() {
            failed += 1;
            if failed <= 8 {
                report.push_str(&format!("CASE {}\n  {}\n", c["case"]["name"], bad.iter().take(3).cloned().collect::<Vec<_>>().join("\n  ")));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    println!("calibration oracle: {n} cases, {ops} operations, {failed} with a mismatch");
    assert!(failed == 0, "{report}");
}
