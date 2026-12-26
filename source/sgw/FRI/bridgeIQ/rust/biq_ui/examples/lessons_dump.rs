// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_net::protocol::BoardRun;
use biq_ui::lessons;
use serde_json::Value;
use std::collections::BTreeMap;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sessions: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let mut out = vec![];
    for s in &sessions {
        let mut runs: Vec<(i64, Option<BoardRun>, Option<BoardRun>)> = vec![];
        for b in s["boards"].as_array().unwrap() {
            let o = if b["open"].is_null() { None } else { Some(BoardRun::from_value(&b["open"]).unwrap()) };
            let c = if b["closed"].is_null() { None } else { Some(BoardRun::from_value(&b["closed"]).unwrap()) };
            runs.push((b["board"].as_i64().unwrap(), o, c));
        }
        let boards: BTreeMap<i64, lessons::Pair> = runs.iter().map(|(n, o, c)| (*n, (o.as_ref(), c.as_ref()))).collect();
        let human: Vec<u8> = s["human"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect();
        out.push(lessons::to_json(&lessons::lessons(&boards, &human)));
    }
    std::fs::write(&a[2], serde_json::to_string(&out).unwrap()).unwrap();
    println!("wrote {} sessions", out.len());
    biq_core::game::exit_clean(0);
}
