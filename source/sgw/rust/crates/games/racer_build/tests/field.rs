// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_build::field::*;
use serde_json::Value;
use std::path::PathBuf;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_default()) }

#[test]
fn entrants_and_brake_factors_match_julia() {
    let start = std::env::var("RACER_BUILD_START").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    let bd = std::env::var("RACER_BUILD_DUMPS").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/bd"));
    let mut n = 0;
    for (track, tag) in [("monza", "mz"), ("watglen", "wg")] {
        let (Ok(c), Ok(d)) = (std::fs::read_to_string(start.join(format!("{track}.cfg.json"))), std::fs::read_to_string(bd.join(format!("{tag}.ready.json")))) else { eprintln!("{track}: skipped"); continue };
        let c: Value = serde_json::from_str(&c).unwrap(); let d: Value = serde_json::from_str(&d).unwrap();
        let mass = d["meta"]["mass"].as_f64().unwrap();
        let specs = c["AISPECS"].as_array().unwrap();
        let f = field("Lotus", specs.len());
        for (i, (ch, drv)) in f.iter().enumerate() {
            assert_eq!(specs[i][0].as_str().unwrap(), *ch, "{track} chassis {i}");
            assert_eq!(specs[i][5].as_str().unwrap(), *drv, "{track} driver {i}");
        }
        let want: Vec<f64> = c["RAI_BRAKE_K"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let got: Vec<f64> = f.iter().map(|(ch, _)| brake_k(mass, ch)).collect();
        assert_eq!(got, want, "{track} RAI_BRAKE_K");
        n += 1;
    }
    assert_eq!(field("ferrari", 7).iter().map(|e| e.0).collect::<Vec<_>>(), ["Lotus", "Eagle", "Brabham", "Cooper", "Honda", "BRM", "Lotus"]);
    assert_eq!(player_chassis("nonsense"), "Lotus");
    if n == 0 { eprintln!("no dumps: only the field rules were checked"); }
}

#[test]
fn a_network_field_leaves_out_the_joiners_cars() {
    let k: Vec<&str> = racer_build::field::field55_skip("55s0", &["55s5"], 7).iter().map(|e| e.0).collect();
    assert_eq!(k, ["55s1", "55s2", "55s3", "55s4", "55s6", "55s7", "55s8"]);
    let k: Vec<&str> = racer_build::field::field55_skip("55s0", &["55S5", "8"], 8).iter().map(|e| e.0).collect();
    assert_eq!(k, ["55s1", "55s2", "55s3", "55s4", "55s6", "55s7"]);
    let c: Vec<&str> = racer_build::field::field_skip("Eagle", &["ferrari"], 6).iter().map(|e| e.0).collect();
    assert_eq!(c, ["Lotus", "Brabham", "Cooper", "Honda", "BRM", "Lotus"]);
    assert_eq!(racer_build::field::field_skip("Eagle", &[], 6), racer_build::field::field("Eagle", 6));
}
