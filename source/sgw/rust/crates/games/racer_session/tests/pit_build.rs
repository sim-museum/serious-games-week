// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::startdata;
use std::path::PathBuf;

fn bits(v: &serde_json::Value) -> Vec<u64> {
    fn f(v: &serde_json::Value, out: &mut Vec<u64>) {
        match v { serde_json::Value::Array(a) => a.iter().for_each(|x| f(x, out)),
            serde_json::Value::Number(n) => out.push(n.as_f64().unwrap().to_bits()),
            serde_json::Value::Bool(b) => out.push(*b as u64),
            serde_json::Value::String(s) => out.push(match s.as_str() { "NaN" => f64::NAN.to_bits(), "Inf" => f64::INFINITY.to_bits(), _ => f64::NEG_INFINITY.to_bits() }),
            serde_json::Value::Null => out.push(f64::NAN.to_bits()),
            _ => {} }
    }
    let mut o = vec![]; f(v, &mut o); o
}

#[test]
fn the_pit_frame_from_data_equals_the_dump() {
    let list = std::env::var("RACER_PIT_DUMPS").unwrap_or_else(|_| ["monza", "watglen", "spa67", "zandvort", "nurburg"].iter().map(|t| format!("{t}={}/data/pit_oracle/{t}.json", env!("CARGO_MANIFEST_DIR"))).collect::<Vec<_>>().join(","));
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let mut bad = 0;
    for ent in list.split(',') {
        let (track, dump) = ent.split_once('=').unwrap();
        let d: serde_json::Value = serde_json::from_slice(&std::fs::read(dump).unwrap()).unwrap();
        let ds = startdata::build(&tracks, &tracks, track, Some(&packd.join(format!("{track}.glue"))), "Lotus", 6, &Default::default()).unwrap();
        for n in &ds.notes { if n.contains("pit") { eprintln!("  [{track}] {n}"); } }
        for k in ["pit_ref_S0", "pit_ref_L", "pit_ref_th0", "pit_ref_kap", "pit_ref_x0", "pit_ref_y0", "pit_ref_lx", "pit_ref_lz", "pit_ref_ls", "pit_ref_s", "pit_T", "pit_dsh", "pit_misc",
                  "PIT_IN", "PIT_BOX", "PIT_END", "PIT_LAP_", "pitline_pit_v", "pitline_pit_d", "pitline_race_v", "pitline_race_d", "pit_shift", "PIT_STALLS", "PITPARK", "PITSTALL_ON", "PITSTALL_STEP"] {
            let (a, b) = (ds.cfg.m.get(k).map(bits), d.get(k).map(bits));
            match (a, b) {
                (Some(a), Some(b)) => { let nd = a.iter().zip(&b).filter(|(x, y)| x != y).count() + a.len().abs_diff(b.len());
                    let first = a.iter().zip(&b).position(|(x, y)| x != y);
                    let ex = first.map(|i| format!(" first at {i}: mine {:e} dump {:e}", f64::from_bits(a[i]), f64::from_bits(b[i]))).unwrap_or_default();
                    eprintln!("  [{track}] {k}: {} values, {nd} differ{ex}", b.len()); if nd > 0 { bad += 1; } }
                (a, b) => { eprintln!("  [{track}] {k}: mine {} dump {}", a.is_some(), b.is_some()); bad += 1; }
            }
        }
    }
    assert_eq!(bad, 0, "{bad} pit keys differ");
}
