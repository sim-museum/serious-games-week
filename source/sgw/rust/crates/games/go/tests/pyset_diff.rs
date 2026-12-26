// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::pyset::{PySet, Pt};
use serde_json::{json, Value};

fn pt(v: &Value) -> Pt {
    (v[0].as_i64().unwrap() as i32, v[1].as_i64().unwrap() as i32)
}

fn pts(v: &Value) -> Vec<Pt> {
    v.as_array().unwrap().iter().map(pt).collect()
}

fn order(s: &PySet) -> Value {
    Value::Array(s.iter().map(|p| json!([p.0, p.1])).collect())
}

#[test]
fn set_order_matches_cpython() {
    let rows = common::golden("pyset.jsonl");
    let (mut ops_n, mut mism) = (0, 0);
    for (ri, r) in rows.iter().enumerate() {
        let mut regs: Vec<PySet> = (0..4).map(|_| PySet::new()).collect();
        let mut trace: Vec<Value> = vec![];
        for op in r["ops"].as_array().unwrap() {
            ops_n += 1;
            let k = op[0].as_str().unwrap();
            let rg = op[1].as_u64().unwrap() as usize;
            match k {
                "lit" | "setlist" => regs[rg] = PySet::from_points(pts(&op[2])),
                "add" => regs[rg].add(pt(&op[2])),
                "discard" => regs[rg].discard(pt(&op[2])),
                "pop" => {
                    let p = regs[rg].pop().unwrap();
                    trace.push(json!(["popped", [p.0, p.1]]));
                }
                "ior" => {
                    if op[2].as_u64().unwrap() as usize != rg {
                        let o = regs[op[2].as_u64().unwrap() as usize].clone();
                        regs[rg].ior(&o);
                    }
                }
                "or" => {
                    let (a, b) = (op[2].as_u64().unwrap() as usize, op[3].as_u64().unwrap() as usize);
                    regs[rg] = if a == b { regs[a].copy() } else { regs[a].union(&regs[b]) };
                }
                "sub" => regs[rg] = regs[op[2].as_u64().unwrap() as usize].difference(&regs[op[3].as_u64().unwrap() as usize]),
                "copy" => regs[rg] = regs[op[2].as_u64().unwrap() as usize].copy(),
                "setdict" => {
                    let mut seen: Vec<Pt> = vec![];
                    for p in pts(&op[2]) {
                        if !seen.contains(&p) {
                            seen.push(p);
                        }
                    }
                    regs[rg] = PySet::from_dict_keys(seen);
                }
                "subdict" => {
                    let mut seen: Vec<Pt> = vec![];
                    for p in pts(&op[3]) {
                        if !seen.contains(&p) {
                            seen.push(p);
                        }
                    }
                    regs[rg] = regs[op[2].as_u64().unwrap() as usize].difference(&PySet::from_dict_keys(seen));
                }
                "comp" => {
                    let (a, b) = (op[2].as_i64().unwrap() as i32, op[3].as_i64().unwrap() as i32);
                    regs[rg] = PySet::from_points((0..a).flat_map(|x| (0..b).map(move |y| (x, y))));
                }
                _ => panic!("op {k}"),
            }
            trace.push(order(&regs[rg]));
        }
        let trace_dbg = trace.clone();
        if Value::Array(trace) != r["trace"] {
            mism += 1;
            if mism < 6 {
                let got = &trace_dbg;
                let want = r["trace"].as_array().unwrap();
                let i = got.iter().zip(want).position(|(a, b)| a != b).unwrap_or(0);
                let mut t = 0;
                let mut opi = 0;
                for (oi, o) in r["ops"].as_array().unwrap().iter().enumerate() {
                    t += if o[0] == "pop" { 2 } else { 1 };
                    if t > i {
                        opi = oi;
                        break;
                    }
                }
                let prev: Vec<String> = r["ops"].as_array().unwrap()[..=opi].iter().map(|o| o.to_string().chars().take(60).collect::<String>()).collect();
                eprintln!("MISMATCH program {ri} trace idx {i} op {opi}: {}\n rust {} \n py   {}\n ops {}", r["ops"][opi].to_string().chars().take(100).collect::<String>(), got[i].to_string().chars().take(200).collect::<String>(), want[i].to_string().chars().take(200).collect::<String>(), prev.join("\n     "));
            }
        }
    }
    eprintln!("pyset: {} programs, {ops_n} operations, {mism} mismatching programs", rows.len());
    assert_eq!(mism, 0);
}
