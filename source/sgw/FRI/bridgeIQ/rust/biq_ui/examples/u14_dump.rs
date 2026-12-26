// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_ui::u14_rules;
use serde_json::{json, Value};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (cmd, inp, out) = (a[1].as_str(), &a[2], &a[3]);
    let input: Value = serde_json::from_str(&std::fs::read_to_string(inp).unwrap()).unwrap();
    let items = input.as_array().unwrap();
    let res: Vec<Value> = match cmd {
        "deps" => items
            .iter()
            .map(|t| match biq_core::bid_dependency::parse_dependencies(t.as_str().unwrap()) {
                Ok(d) => json!({"ok": true, "err": "", "lines": d.iter().map(|x| x.text()).collect::<Vec<_>>()}),
                Err(e) => json!({"ok": false, "err": e, "lines": []}),
            })
            .collect(),
        "catalogue" => items
            .iter()
            .map(|p| {
                let cat = u14_rules::read_catalogue(std::path::Path::new(p.as_str().unwrap()));
                let tmp = std::env::temp_dir().join(format!("u14_cat_{}.json", std::process::id()));
                u14_rules::write_catalogue(&tmp, &cat).unwrap();
                let v: Value = serde_json::from_str(&std::fs::read_to_string(&tmp).unwrap()).unwrap();
                let _ = std::fs::remove_file(&tmp);
                v
            })
            .collect(),
        "lead" => items
            .iter()
            .map(|c| {
                let cards: Vec<Card> = c["cards"].as_array().unwrap().iter().map(|x| Card::from_str(x.as_str().unwrap()).unwrap()).collect();
                let trump = c["trump"].as_bool().unwrap();
                let partners = c["partners"].as_bool().unwrap();
                let card = biq_core::play::native_lead::pick_card_from_suit(&cards, trump, partners, if trump { Some(HEARTS) } else { None }).unwrap();
                json!(card.to_str())
            })
            .collect(),
        _ => panic!("unknown command {cmd}"),
    };
    std::fs::write(out, serde_json::to_string(&res).unwrap()).unwrap();
}
