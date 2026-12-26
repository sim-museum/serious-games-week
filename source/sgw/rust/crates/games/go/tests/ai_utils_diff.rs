// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::ai_constants::*;
use go::utils::*;
use iq_common::pyrandom::PyRandom;

fn f(v: &serde_json::Value) -> f64 {
    v.as_f64().unwrap()
}

#[test]
fn utils_match_python() {
    let mut counts = [0usize; 6];
    for r in common::golden("ai_utils.jsonl") {
        match r["t"].as_str().unwrap() {
            "wsel" => {
                let ws: Vec<f64> = r["w"].as_array().unwrap().iter().map(f).collect();
                let items: Vec<(usize, f64)> = ws.iter().cloned().enumerate().collect();
                let mut rng = PyRandom::new(r["seed"].as_u64().unwrap() as u128);
                let sel = weighted_selection_without_replacement(&items, |t| t.1, r["n"].as_u64().unwrap() as usize, &mut rng);
                let got: Vec<u64> = sel.iter().map(|t| t.0 as u64).collect();
                let want: Vec<u64> = r["sel"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
                assert_eq!(got, want, "wsel {r}");
                assert_eq!(rng.random().to_bits(), f(&r["next"]).to_bits(), "rng next after wsel");
                counts[0] += 1;
            }
            "i1" => {
                let tab = match r["name"].as_str().unwrap() {
                    "CALIBRATED_RANK_ELO" => CALIBRATED_RANK_ELO,
                    "AI_WEIGHTED_ELO" => AI_WEIGHTED_ELO,
                    _ => AI_SCORELOSS_ELO,
                };
                for (x, y) in r["xs"].as_array().unwrap().iter().zip(r["ys"].as_array().unwrap()) {
                    assert_eq!(interp1d(tab, f(x)).to_bits(), f(y).to_bits(), "{} at {x}", r["name"]);
                    counts[1] += 1;
                }
            }
            "i2" => {
                let (xs, ys, m): (&[f64], &[f64], Vec<&[f64]>) = match r["name"].as_str().unwrap() {
                    "AI_LOCAL_ELO_GRID" => (&AI_LOCAL_ELO_GRID_XS, &AI_LOCAL_ELO_GRID_YS, AI_LOCAL_ELO_GRID_M.iter().map(|r| &r[..]).collect()),
                    "AI_TENUKI_ELO_GRID" => (&AI_TENUKI_ELO_GRID_XS, &AI_TENUKI_ELO_GRID_YS, AI_TENUKI_ELO_GRID_M.iter().map(|r| &r[..]).collect()),
                    "AI_TERRITORY_ELO_GRID" => (&AI_TERRITORY_ELO_GRID_XS, &AI_TERRITORY_ELO_GRID_YS, AI_TERRITORY_ELO_GRID_M.iter().map(|r| &r[..]).collect()),
                    "AI_INFLUENCE_ELO_GRID" => (&AI_INFLUENCE_ELO_GRID_XS, &AI_INFLUENCE_ELO_GRID_YS, AI_INFLUENCE_ELO_GRID_M.iter().map(|r| &r[..]).collect()),
                    _ => (&AI_PICK_ELO_GRID_XS, &AI_PICK_ELO_GRID_YS, AI_PICK_ELO_GRID_M.iter().map(|r| &r[..]).collect()),
                };
                for (p, v) in r["pts"].as_array().unwrap().iter().zip(r["vals"].as_array().unwrap()) {
                    let got = interp2d(xs, ys, &m, f(&p[0]), f(&p[1]));
                    assert_eq!(got.to_bits(), f(v).to_bits(), "{} at {p}", r["name"]);
                    counts[2] += 1;
                }
            }
            "ec" => {
                let th: Vec<f64> = r["th"].as_array().unwrap().iter().map(f).collect();
                assert_eq!(evaluation_class(f(&r["pl"]), &th) as u64, r["r"].as_u64().unwrap(), "{r}");
                counts[3] += 1;
            }
            "fv" => {
                assert_eq!(format_visits(r["n"].as_i64().unwrap()), r["r"].as_str().unwrap(), "{r}");
                counts[4] += 1;
            }
            "v2g" => {
                let (sx, sy) = (r["sx"].as_i64().unwrap() as i32, r["sy"].as_i64().unwrap() as i32);
                let arr: Vec<i64> = (0..(sx * sy + 1) as i64).collect();
                let g = var_to_grid(&arr, (sx, sy));
                let want: Vec<Vec<i64>> = r["g"].as_array().unwrap().iter().map(|row| row.as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect()).collect();
                assert_eq!(g, want);
                counts[5] += 1;
            }
            t => panic!("row type {t}"),
        }
    }
    eprintln!("ai_utils: wsel {} interp1d {} interp2d {} evalclass {} visits {} grid {}", counts[0], counts[1], counts[2], counts[3], counts[4], counts[5]);
}
