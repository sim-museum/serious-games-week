// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_ui::scoretab::{self, Row, Table, View};
use serde_json::{json, Value};

fn spec_table(v: &Value) -> Table {
    let mut t = Table::default();
    t.method = v["method"].as_str().unwrap_or("Teams").to_string();
    t.date = v["date"].as_str().unwrap_or("").to_string();
    for (i, n) in v["names"].as_array().unwrap().iter().enumerate() {
        t.names[i] = n.as_str().unwrap().to_string();
    }
    for r in v["rows"].as_array().unwrap() {
        let declarer = r["declarer"].as_str().and_then(|s| s.chars().next()).and_then(seat_from_char);
        let contract = r["contract"].as_str().and_then(|c| scoretab::parse_contract(c, declarer.unwrap_or(NORTH)));
        let n = r["number"].as_i64().unwrap();
        let (dealer, vul) = scoretab::dealer_vul(n);
        t.rows.push(Row {
            board_number: n,
            pavlicek: r["pavlicek"].as_str().unwrap().to_string(),
            dealer,
            vul,
            contract,
            declarer: if contract.is_some() { declarer } else { None },
            tricks: r["tricks"].as_i64().unwrap(),
            ns: r["ns"].as_i64().unwrap(),
            ew: r["ew"].as_i64().unwrap(),
            ns_system: r["ns_system"].as_str().unwrap().to_string(),
            ew_system: r["ew_system"].as_str().unwrap().to_string(),
            imps: r["imps"].as_i64().map(|x| x as i32),
            mp: r["mp"].as_f64(),
            closed: false,
            run: None,
        });
    }
    t
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cmd = a.get(1).map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "dump" => {
            let text = String::from_utf8_lossy(&std::fs::read(&a[2]).unwrap()).into_owned();
            let t = match Table::from_qss(&text) {
                Ok(t) => t,
                Err(e) => {
                    println!("{}", json!({"error": e}));
                    return;
                }
            };
            let rows: Vec<Value> = t.rows.iter().map(|r| json!({"number": r.board_number, "pavlicek": r.pavlicek, "tricks": r.tricks, "ns": r.ns, "ew": r.ew, "imps": r.imps, "mp": r.mp})).collect();
            let views: Vec<Value> = (0..t.rows.len())
                .map(|i| {
                    Value::Array(
                        View::ALL
                            .iter()
                            .map(|&v| match t.metric(i, v) {
                                scoretab::Metric::None => Value::Null,
                                scoretab::Metric::Int(x) => json!(x),
                                scoretab::Metric::Float(x) => json!(x),
                            })
                            .collect(),
                    )
                })
                .collect();
            println!("{}", json!({"method": t.method, "date": t.date, "names": t.names, "rows": rows, "views": views}));
        }
        "roundtrip" => {
            let text = String::from_utf8_lossy(&std::fs::read(&a[2]).unwrap()).into_owned();
            let t = Table::from_qss(&text).expect("a table");
            std::fs::write(&a[3], t.to_qss()).unwrap();
        }
        "write" => {
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&a[2]).unwrap()).unwrap();
            std::fs::write(&a[3], spec_table(&v).to_qss()).unwrap();
        }
        "html" => {
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&a[2]).unwrap()).unwrap();
            std::fs::write(&a[3], scoretab::export_html(&spec_table(&v))).unwrap();
        }
        _ => {
            eprintln!("usage: qss_tool dump|roundtrip|write|html ...");
            std::process::exit(2);
        }
    }
}
